#include "selector.h"

#include <charconv>

#include "values.h"

namespace wt {
namespace {

bool wordChar(char c) {
    return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_';
}

class Parser {
public:
    Parser(std::string_view text, std::string& error) : text_(text), error_(error) {}

    std::vector<Selector> list() {
        std::vector<Selector> out;
        if (text_.size() > kMaxSelectorBytes) return fail("it is too long");
        do {
            Selector s;
            bool child = false;
            while (true) {
                Compound c;
                space();
                if (!compound(c)) return fail(why_);
                c.child = child;
                s.compounds.push_back(std::move(c));
                if (s.compounds.size() > kMaxCompounds) return fail("it has too many steps");
                space();
                if (done() || peek() == ',') break;
                child = eat('>');
            }
            int groups = 0;
            for (const auto& c : s.compounds) groups += !c.stateGroup.empty();
            if (groups > 1) return fail("it names more than one state group");
            out.push_back(std::move(s));
        } while (eat(','));
        return out;
    }

private:
    std::vector<Selector> fail(const char* why) {
        error_ = std::string("Selector not understood (") + why + "): " + std::string(text_.substr(0, 120));
        return {};
    }
    bool done() const { return pos_ >= text_.size(); }
    char peek() const { return done() ? '\0' : text_[pos_]; }
    bool eat(char c) { return peek() == c ? ++pos_, true : false; }
    void space() { while (peek() == ' ' || peek() == '\t' || peek() == '\n' || peek() == '\r') ++pos_; }
    std::string word(bool dots) {
        size_t start = pos_;
        while (wordChar(peek()) || (dots && peek() == '.')) ++pos_;
        return std::string(text_.substr(start, pos_ - start));
    }

    bool compound(Compound& c) {
        size_t start = pos_;
        if (text_.substr(pos_, 5) == ":root") { pos_ += 5; c.root = true; }
        else if (!eat('*')) c.type = word(true);
        if (pos_ == start) { why_ = "expected an element"; if (peek() != '#') return false; }
        if (eat('#')) {
            c.name = word(false);
            if (c.name.empty()) { why_ = "expected a name after #"; return false; }
        }
        while (eat('[')) {
            size_t end = text_.find(']', pos_);
            if (end == text_.npos) { why_ = "missing ]"; return false; }
            auto body = trim(text_.substr(pos_, end - pos_));
            pos_ = end + 1;
            constexpr std::string_view kId = "AutomationProperties.AutomationId=";
            if (body.starts_with(kId) && body.size() > kId.size()) { c.automationId = body.substr(kId.size()); continue; }
            auto [last, ec] = std::from_chars(body.data(), body.data() + body.size(), c.index);
            if (ec != std::errc() || last != body.data() + body.size() || c.index < 1) {
                why_ = "[ ] takes a position or AutomationProperties.AutomationId=...";
                return false;
            }
        }
        if (eat('@')) {
            c.stateGroup = word(false);
            if (c.stateGroup.empty()) { why_ = "expected a state group after @"; return false; }
        }
        if (!done() && peek() != ',' && peek() != '>' && peek() != ' ' && peek() != '\t' && peek() != '\n' && peek() != '\r') {
            why_ = "unexpected character";
            return false;
        }
        return true;
    }

    std::string_view text_;
    std::string& error_;
    const char* why_ = "";
    size_t pos_ = 0;
};

bool sameType(std::string_view full, std::string_view pattern) {
    if (full == pattern) return true;
    return pattern.find('.') == pattern.npos && full.size() > pattern.size() && full.ends_with(pattern) &&
           full[full.size() - pattern.size() - 1] == '.';
}

enum class Match { Yes, No, Never };

// Matches compounds [0, last] ending at `node`; `at` receives the node that
// matched compound `want`. Never: a search went all the way up without finding
// anything. One that starts further up sees even less, so every search around
// it can stop too. Without that, "A A A A..." takes ages, and Explorer waits.
Match matchFrom(const std::vector<Compound>& cs, size_t last, const Node* node, size_t want, const Node** at) {
    if (!node || !cs[last].matches(*node)) return Match::No;
    if (last == want && at) *at = node;
    if (last == 0) return Match::Yes;
    if (cs[last].child) return matchFrom(cs, last - 1, node->parent(), want, at);
    for (const Node* up = node->parent(); up; up = up->parent())
        if (Match m = matchFrom(cs, last - 1, up, want, at); m != Match::No) return m;
    return Match::Never;
}

}  // namespace

bool Compound::matches(const Node& node) const {
    if (!name.empty() && node.name() != name) return false;
    if (!type.empty() && !sameType(node.type(), type)) return false;
    if (root && node.parent()) return false;
    if (index && node.index() != index) return false;
    return automationId.empty() || node.automationId() == automationId;
}

bool Selector::matches(const Node& node) const {
    return matchFrom(compounds, compounds.size() - 1, &node, compounds.size(), nullptr) == Match::Yes;
}

const Node* Selector::stateOwner(const Node& node, std::string& group) const {
    for (size_t i = 0; i < compounds.size(); ++i) {
        if (compounds[i].stateGroup.empty()) continue;
        const Node* at = nullptr;
        if (matchFrom(compounds, compounds.size() - 1, &node, i, &at) != Match::Yes) return nullptr;
        group = compounds[i].stateGroup;
        return at;
    }
    return nullptr;
}

std::vector<Selector> parseSelectors(std::string_view text, std::string& error) {
    return Parser(trim(text), error).list();
}

}  // namespace wt
