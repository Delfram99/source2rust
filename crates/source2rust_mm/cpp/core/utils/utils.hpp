#pragma once

#include <cstddef>

namespace source2rust::utils
{

void SetError(char* error, std::size_t max_length, const char* message);

}  // namespace source2rust::utils
