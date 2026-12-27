// Strict, small JSON reader and writer. style.json can come from a shared
// theme, so the reader has hard limits and accepts nothing beyond RFC 8259.
#pragma once
#include <cstddef>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace wt::json {

inline constexpr size_t kMaxBytes = 1024 * 1024;
inline constexpr int kMaxDepth = 24;
inline constexpr size_t kMaxValues = 50'000;

struct Error : std::runtime_error {
    using std::runtime_error::runtime_error;
};

class Value {
public:
    enum class Type { Null, Bool, Number, String, Array, Object };
    using Member = std::pair<std::string, Value>;

    Value() = default;
    Value(bool b) : type_(Type::Bool), bool_(b) {}
    Value(double n) : type_(Type::Number), number_(n) {}
    Value(int n) : Value(static_cast<double>(n)) {}
    Value(unsigned n) : Value(static_cast<double>(n)) {}
    Value(size_t n) : Value(static_cast<double>(n)) {}
    Value(std::string s) : type_(Type::String), string_(std::move(s)) {}
    Value(std::string_view s) : Value(std::string(s)) {}
    Value(const char* s) : Value(std::string(s)) {}

    static Value array() { return Value(Type::Array); }
    static Value object() { return Value(Type::Object); }

    Type type() const { return type_; }
    bool is(Type t) const { return type_ == t; }
    bool boolean() const { return bool_; }
    double number() const { return number_; }
    const std::string& string() const { return string_; }
    const std::vector<Value>& items() const { return items_; }
    const std::vector<Member>& members() const { return members_; }

    // Null when absent.
    const Value* find(std::string_view key) const;

    Value& push(Value v) { items_.push_back(std::move(v)); return *this; }
    Value& set(std::string key, Value v);

private:
    explicit Value(Type t) : type_(t) {}
    Type type_ = Type::Null;
    bool bool_ = false;
    double number_ = 0;
    std::string string_;
    std::vector<Value> items_;
    std::vector<Member> members_;
};

struct Limits {
    size_t bytes = kMaxBytes;
    size_t values = kMaxValues;
    int depth = kMaxDepth;
};

// Throws Error. Only answers from our own DLL get higher limits.
Value parse(std::string_view text, const Limits& limits = {});
std::string write(const Value& value);

}  // namespace wt::json
