#pragma once

namespace source2rust::extensions
{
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

bool Busy() noexcept;
}  // namespace source2rust::extensions
