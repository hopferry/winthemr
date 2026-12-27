#include "guard.h"

#include <cstdlib>

#include "json.h"

namespace wt {

std::string AttachRecord::encode() const {
    auto v = json::Value::object();
    v.set("pid", static_cast<double>(pid));
    // Kept as text: a FILETIME does not fit a double exactly.
    v.set("processStart", std::to_string(processStart));
    v.set("attachedAt", static_cast<double>(attachedAt));
    v.set("bootAt", static_cast<double>(bootAt));
    v.set("crashes", crashes);
    return json::write(v);
}

std::optional<AttachRecord> AttachRecord::decode(const std::string& text) {
    try {
        auto v = json::parse(text);
        auto num = [&](const char* key) {
            const auto* n = v.find(key);
            if (!n || !n->is(json::Value::Type::Number)) throw json::Error(key);
            return n->number();
        };
        AttachRecord r;
        r.pid = static_cast<uint32_t>(num("pid"));
        r.attachedAt = static_cast<int64_t>(num("attachedAt"));
        r.bootAt = static_cast<int64_t>(num("bootAt"));
        r.crashes = static_cast<int>(num("crashes"));
        if (const auto* s = v.find("processStart"); s && s->is(json::Value::Type::String)) r.processStart = std::strtoll(s->string().c_str(), nullptr, 10);
        return r;
    } catch (const json::Error&) {
        return {};
    }
}

GuardVerdict judge(const GuardInput& in) {
    if (!in.last) return {};
    const auto& last = *in.last;
    // The boot time is computed from two clocks, so allow a little drift.
    int64_t drift = in.bootAt - last.bootAt;
    if (drift > 60 || drift < -60) return {};
    if (in.stillRunning) {
        // Survived the danger period: earlier crashes no longer count.
        return {in.now - last.attachedAt > kCrashWindowSeconds ? 0 : last.crashes, false};
    }
    // Without an end time, now is the latest it can have ended.
    int64_t ended = in.endedAt ? in.endedAt : in.now;
    if (ended - last.attachedAt > kCrashWindowSeconds) return {};
    int crashes = last.crashes + 1;
    return {crashes, crashes >= kCrashLimit};
}

}  // namespace wt
