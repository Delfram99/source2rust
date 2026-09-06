#include "utils.hpp"

#include <cstdio>

namespace source2rust::utils
{

void SetError(char* error, std::size_t maxlen, const char* message)
{
    if (error != nullptr && maxlen > 0)
    {
        std::snprintf(error, maxlen, "%s", message);
    }
}

}  // namespace source2rust::utils
