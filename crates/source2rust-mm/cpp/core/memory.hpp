#pragma once

#ifdef _WIN32
#define MODULE_DIR "bin/win64"
#define MODULE_PREFIX ""
#define MODULE_EXT ".dll"
#else
#define MODULE_DIR "bin/linuxsteamrt64"
#define MODULE_PREFIX "lib"
#define MODULE_EXT ".so"
#endif
