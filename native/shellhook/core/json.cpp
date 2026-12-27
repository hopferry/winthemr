#include "json.h"

#include <charconv>
#include <cmath>
#include <cstdint>

namespace wt::json {

const Value* Value::find(std::string_view key) const {
    for (const auto& [name, value] : members_)
        if (name == key) return &value;
    return nullptr;
}

Value& Value::set(std::string key, Value v) {
    for (auto& [name, value] : members_) {
        if (name == key) { value = std::move(v); return *this; }
    }
    members_.emplace_back(std::move(key), std::move(v));
    return *this;
}

namespace {

class Reader {
public:
    Reader(std::string_view text, const Limits& limits) : text_(text), limits_(limits) {}

    Value document() {
        if (text_.size() > limits_.bytes) fail("the file is too large");
        if (text_.starts_with("\xEF\xBB\xBF")) pos_ = 3;
        Value v = value(0);
        space();
        if (pos_ != text_.size()) fail("unexpected text after the end");
        return v;
    }

private:
    [[noreturn]] void fail(const char* what) const {
        throw Error("Not valid JSON at byte " + std::to_string(pos_) + ": " + what);
    }
    bool more() const { return pos_ < text_.size(); }
    char peek() const { return more() ? text_[pos_] : '\0'; }
    char next() {
        if (!more()) fail("unexpected end");
        return text_[pos_++];
    }
    void space() {
        while (more() && (peek() == ' ' || peek() == '\t' || peek() == '\n' || peek() == '\r')) ++pos_;
    }
    void word(std::string_view w) {
        if (text_.substr(pos_, w.size()) != w) fail("unknown word");
        pos_ += w.size();
    }

    Value value(int depth) {
        if (depth > limits_.depth) fail("nested too deeply");
        if (++count_ > limits_.values) fail("too many values");
        space();
        switch (peek()) {
            case '{': return object(depth);
            case '[': return array(depth);
            case '"': return string();
            case 't': word("true"); return true;
            case 'f': word("false"); return false;
            case 'n': word("null"); return {};
            default: return number();
        }
    }

    Value object(int depth) {
        next();
        Value v = Value::object();
        space();
        if (peek() == '}') { next(); return v; }
        while (true) {
            space();
            if (peek() != '"') fail("expected a name");
            std::string key = string();
            if (v.find(key)) fail("a name is used twice");
            space();
            if (next() != ':') fail("expected ':'");
            v.set(std::move(key), value(depth + 1));
            space();
            char c = next();
            if (c == '}') return v;
            if (c != ',') fail("expected ',' or '}'");
        }
    }

    Value array(int depth) {
        next();
        Value v = Value::array();
        space();
        if (peek() == ']') { next(); return v; }
        while (true) {
            v.push(value(depth + 1));
            space();
            char c = next();
            if (c == ']') return v;
            if (c != ',') fail("expected ',' or ']'");
        }
    }

    // from_chars is laxer than JSON about the shape ("01", ".5"), so the shape
    // is checked first.
    Value number() {
        size_t start = pos_;
        auto digits = [&] {
            size_t from = pos_;
            while (peek() >= '0' && peek() <= '9') ++pos_;
            if (pos_ == from) fail("expected a value");
        };
        if (peek() == '-') ++pos_;
        if (peek() == '0') ++pos_; else digits();
        if (peek() == '.') { ++pos_; digits(); }
        if (peek() == 'e' || peek() == 'E') {
            ++pos_;
            if (peek() == '+' || peek() == '-') ++pos_;
            digits();
        }
        double d = 0;
        auto [end, ec] = std::from_chars(text_.data() + start, text_.data() + pos_, d);
        if (ec != std::errc() || end != text_.data() + pos_ || !std::isfinite(d)) fail("number out of range");
        return d;
    }

    uint32_t hex4() {
        uint32_t v = 0;
        for (int i = 0; i < 4; ++i) {
            char c = next();
            v <<= 4;
            if (c >= '0' && c <= '9') v |= c - '0';
            else if (c >= 'a' && c <= 'f') v |= c - 'a' + 10;
            else if (c >= 'A' && c <= 'F') v |= c - 'A' + 10;
            else fail("bad \\u escape");
        }
        return v;
    }

    static void utf8(std::string& out, uint32_t c) {
        if (c < 0x80) out += static_cast<char>(c);
        else if (c < 0x800) { out += static_cast<char>(0xC0 | c >> 6); out += static_cast<char>(0x80 | (c & 63)); }
        else if (c < 0x10000) {
            out += static_cast<char>(0xE0 | c >> 12);
            out += static_cast<char>(0x80 | (c >> 6 & 63));
            out += static_cast<char>(0x80 | (c & 63));
        } else {
            out += static_cast<char>(0xF0 | c >> 18);
            out += static_cast<char>(0x80 | (c >> 12 & 63));
            out += static_cast<char>(0x80 | (c >> 6 & 63));
            out += static_cast<char>(0x80 | (c & 63));
        }
    }

    // Copies one non-ASCII character after checking it is well-formed UTF-8.
    void copyUtf8(std::string& out, unsigned char lead) {
        int extra = lead >= 0xF0 && lead < 0xF5 ? 3 : lead >= 0xE0 && lead < 0xF0 ? 2 : lead >= 0xC2 && lead < 0xE0 ? 1 : -1;
        if (extra < 0) fail("not UTF-8");
        uint32_t c = lead & (0x3F >> extra);
        out += static_cast<char>(lead);
        for (int i = 0; i < extra; ++i) {
            unsigned char b = static_cast<unsigned char>(next());
            if ((b & 0xC0) != 0x80) fail("not UTF-8");
            c = c << 6 | (b & 63);
            out += static_cast<char>(b);
        }
        if ((extra == 2 && c < 0x800) || (extra == 3 && (c < 0x10000 || c > 0x10FFFF)) || (c >= 0xD800 && c < 0xE000))
            fail("not UTF-8");
    }

    std::string string() {
        next();
        std::string out;
        while (true) {
            unsigned char c = static_cast<unsigned char>(next());
            if (c == '"') return out;
            if (c < 0x20) fail("control character in text");
            if (c >= 0x80) { copyUtf8(out, c); continue; }
            if (c != '\\') { out += static_cast<char>(c); continue; }
            switch (next()) {
                case '"': out += '"'; break;
                case '\\': out += '\\'; break;
                case '/': out += '/'; break;
                case 'b': out += '\b'; break;
                case 'f': out += '\f'; break;
                case 'n': out += '\n'; break;
                case 'r': out += '\r'; break;
                case 't': out += '\t'; break;
                case 'u': {
                    uint32_t u = hex4();
                    if (u >= 0xD800 && u < 0xDC00) {
                        if (next() != '\\' || next() != 'u') fail("bad surrogate pair");
                        uint32_t low = hex4();
                        if (low < 0xDC00 || low > 0xDFFF) fail("bad surrogate pair");
                        u = 0x10000 + ((u - 0xD800) << 10) + (low - 0xDC00);
                    } else if (u >= 0xDC00 && u < 0xE000) fail("bad surrogate pair");
                    utf8(out, u);
                    break;
                }
                default: fail("unknown escape");
            }
        }
    }

    std::string_view text_;
    Limits limits_;
    size_t pos_ = 0;
    size_t count_ = 0;
};

void writeString(std::string& out, std::string_view s) {
    static constexpr char kHex[] = "0123456789abcdef";
    out += '"';
    for (char ch : s) {
        auto c = static_cast<unsigned char>(ch);
        if (c == '"' || c == '\\') { out += '\\'; out += ch; }
        else if (c == '\n') out += "\\n";
        else if (c < 0x20) { out += "\\u00"; out += kHex[c >> 4]; out += kHex[c & 15]; }
        else out += ch;
    }
    out += '"';
}

void writeValue(std::string& out, const Value& v) {
    switch (v.type()) {
        case Value::Type::Null: out += "null"; break;
        case Value::Type::Bool: out += v.boolean() ? "true" : "false"; break;
        case Value::Type::Number: {
            char buffer[32];
            auto end = std::to_chars(buffer, buffer + sizeof buffer, std::isfinite(v.number()) ? v.number() : 0.0).ptr;
            out.append(buffer, end);
            break;
        }
        case Value::Type::String: writeString(out, v.string()); break;
        case Value::Type::Array: {
            out += '[';
            bool first = true;
            for (const auto& item : v.items()) {
                if (!first) out += ',';
                first = false;
                writeValue(out, item);
            }
            out += ']';
            break;
        }
        case Value::Type::Object: {
            out += '{';
            bool first = true;
            for (const auto& [key, item] : v.members()) {
                if (!first) out += ',';
                first = false;
                writeString(out, key);
                out += ':';
                writeValue(out, item);
            }
            out += '}';
            break;
        }
    }
}

}  // namespace

Value parse(std::string_view text, const Limits& limits) { return Reader(text, limits).document(); }

std::string write(const Value& value) {
    std::string out;
    writeValue(out, value);
    return out;
}

}  // namespace wt::json
