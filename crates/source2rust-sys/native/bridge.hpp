#pragma once

namespace source2rust::raw_sdk
{
using Function = void (*)();

struct Api
{
    Function (*resolve)(const unsigned char*);
};

extern thread_local unsigned call_depth;

struct CallScope
{
    CallScope() noexcept
    {
        ++call_depth;
    }

    ~CallScope()
    {
        --call_depth;
    }

    CallScope(const CallScope&) = delete;
    CallScope& operator=(const CallScope&) = delete;
};

inline bool Dispatching() noexcept
{
    return call_depth != 0;
}

const void* GetInterface(const char* name) noexcept;
bool Available(const char* service) noexcept;
}  // namespace source2rust::raw_sdk
