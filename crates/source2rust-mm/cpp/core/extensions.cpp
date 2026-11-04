#include "extensions.hpp"
#include "source2rust_ffi.hpp"

namespace source2rust::extensions
{
thread_local unsigned call_depth = 0;

bool Busy() noexcept
{
    return call_depth != 0 || s2r_extensions_busy();
}
}  // namespace source2rust::extensions
