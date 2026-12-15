#include "logger.hpp"

#include "core_config.hpp"
#include "dispatch.hpp"
#include "log_files.hpp"
#include "engine2/ivengineserver2.h"
#include "interfaces/interfaces.h"
#include "tier0/convar.h"
#include "tier0/dbg.h"
#include "tier0/smartptr.h"
#include "source2rust_ffi.hpp"
#include "version_gen.hpp"

#include <atomic>
#include <mutex>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#ifdef _WIN32
#include <windows.h>
#endif

namespace source2rust::logger
{

namespace
{

constexpr const char* kAnsiReset = "\x1b[0m";
constexpr const char* kAnsiBoldOrange = "\x1b[1;38;2;255;165;0m";
constexpr const char* kAnsiWhite = "\x1b[38;2;238;238;238m";
constexpr const char* kAnsiBoldYellow = "\x1b[1;38;2;181;137;0m";
constexpr const char* kAnsiBoldRed = "\x1b[1;38;2;220;50;47m";
constexpr const char* kAnsiGreen = "\x1b[38;2;0;190;0m";

std::mutex g_Mutex;
std::optional<LogFiles> g_Files;
thread_local bool g_GameThread = false;
thread_local bool g_InGameLog = false;
std::atomic_bool g_ConsoleEcho{true};
constexpr std::size_t kMaxQueuedGameBytes = 256 * 1024;
std::atomic_size_t g_QueuedGameBytes{0};
std::vector<std::string> g_QueuedGameLines;
bool g_FileErrorReported = false;

#ifdef _WIN32
UINT g_PreviousOutputCP = 0;
HANDLE g_EnabledVtOutput = nullptr;
#endif

struct Style
{
    const char* name;
    const char* color;
};

Style GetStyle(std::uint32_t level) noexcept
{
    switch (level)
    {
        case LOG_WARN:
            return {"WARN", kAnsiBoldYellow};
        case LOG_ERROR:
            return {"ERROR", kAnsiBoldRed};
        default:
            return {"INFO", kAnsiWhite};
    }
}

std::tm LocalTime()
{
    const auto now = std::time(nullptr);
    std::tm time{};
#ifdef _WIN32
    if (localtime_s(&time, &now) != 0)
#else
    if (!localtime_r(&now, &time))
#endif
        throw std::runtime_error("could not read local time");
    return time;
}

std::string Tagged(const char* tag, std::string_view text)
{
    if (!tag)
        return std::string(text);

    const std::string_view name(tag);
    std::string result;
    result.reserve(name.size() + text.size() + 3);
    result.append("[").append(name).append("] ").append(text);
    return result;
}

std::string PlainText(std::string text)
{
    // Console tables can contain ANSI colours. File and game logs use plain text.
    for (auto pos = text.find("\x1b["); pos != std::string::npos; pos = text.find("\x1b[", pos))
    {
        const auto end = text.find_first_not_of("0123456789;:", pos + 2);
        if (end != std::string::npos && text[end] == 'm')
            text.erase(pos, end - pos + 1);
        else
            ++pos;
    }
    return text;
}

void Console(std::uint32_t level, std::string_view text, const char* tag = nullptr, std::string_view prefix = {})
{
    const Style style = GetStyle(level);
    std::string output;
    output.reserve(prefix.size() + text.size() + 128);
    output.append(prefix);
    output.append(kAnsiBoldOrange).append("[").append(PLUGIN_NAME).append("]").append(kAnsiReset);
    output.append(style.color).append("[").append(style.name).append("]").append(kAnsiReset).append(" ");
    output.append(kAnsiGreen);
    if (tag)
        output.append("[").append(tag).append("] ");
    output.append(text).append(kAnsiReset).append("\n");
    LoggingSystem_LogDirect(LOG_CONSOLE, LS_MESSAGE, output.c_str());
}

void SaveDiagnostic(const JournalOutput& output)
{
    if (output.diagnostic.empty())
        return;
    try
    {
        g_Files->WriteFatal(LocalTime(), output.diagnostic);
    }
    catch (const std::exception&)
    {
        // The console can still report the failure if the fallback file is unwritable.
    }
}

void PrintJournalOutput(const JournalOutput& output)
{
    if (!output.closedSessions.empty() && g_ConsoleEcho.load(std::memory_order_relaxed))
        Console(LOG_INFO, std::string_view(output.closedSessions).substr(0, output.closedSessions.size() - 1));
    if (!output.diagnostic.empty())
        Console(LOG_ERROR, output.diagnostic);
}

}  // namespace

void Initialize(const char* gameDirectory)
{
#ifdef _WIN32
    const HANDLE output = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD mode = 0;
    if (GetConsoleMode(output, &mode))
    {
        if (!(mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING) && SetConsoleMode(output, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING))
            g_EnabledVtOutput = output;

        const UINT codePage = GetConsoleOutputCP();
        if (codePage != 0 && codePage != CP_UTF8 && SetConsoleOutputCP(CP_UTF8))
            g_PreviousOutputCP = codePage;
    }
#endif

    const ConVarRefAbstract echo("sv_logecho", true);
    SetConsoleEcho(!echo.IsValidRef() || !echo.IsConVarDataAvailable() || echo.GetBool());

    std::lock_guard lock(g_Mutex);
    g_GameThread = true;
    g_Files.emplace(gameDirectory, g_CoreConfig.LoggingMode(), PLUGIN_VERSION, g_CoreConfig.LogTimeFormat());
    g_FileErrorReported = false;
}

void SetConsoleEcho(bool enabled) noexcept
{
    g_ConsoleEcho.store(enabled, std::memory_order_relaxed);
}

void MapStart(const char* mapName)
{
    if (!g_CoreConfig.LoggingEnabled())
        return;
    const std::string_view map = mapName ? mapName : "";
    JournalOutput output;
    bool announce = false;
    {
        std::lock_guard lock(g_Mutex);
        if (!g_Files)
            return;
        try
        {
            announce = g_Files->MapStart(LocalTime(), map, output);
        }
        catch (const std::exception& error)
        {
            output.AddDiagnostic(error.what());
        }
        SaveDiagnostic(output);
    }
    PrintJournalOutput(output);
    if (announce)
        Write(LOG_INFO, ("-------- Mapchange to " + std::string(map) + " --------").c_str());
}

void FlushGameLog()
{
    if (g_QueuedGameBytes.load(std::memory_order_relaxed) == 0)
        return;

    std::vector<std::string> lines;
    {
        std::lock_guard lock(g_Mutex);
        lines.swap(g_QueuedGameLines);
        g_QueuedGameBytes.store(0, std::memory_order_relaxed);
    }
    for (const auto& line : lines)
        g_pEngineServer->LogPrint(line.c_str());
}

void Shutdown()
{
    JournalOutput output;
    {
        std::lock_guard lock(g_Mutex);
        try
        {
            if (g_Files && g_CoreConfig.LoggingEnabled())
                g_Files->Close(LocalTime(), output);
        }
        catch (const std::exception& error)
        {
            output.AddDiagnostic(error.what());
        }
        SaveDiagnostic(output);
        g_Files.reset();
        g_FileErrorReported = false;
    }
    FlushGameLog();
    g_GameThread = false;
    PrintJournalOutput(output);

#ifdef _WIN32
    const UINT previous = std::exchange(g_PreviousOutputCP, 0u);
    if (previous != 0 && GetConsoleOutputCP() == CP_UTF8)
        SetConsoleOutputCP(previous);

    const HANDLE handle = std::exchange(g_EnabledVtOutput, nullptr);
    DWORD mode = 0;
    if (handle && handle == GetStdHandle(STD_OUTPUT_HANDLE) && GetConsoleMode(handle, &mode))
        SetConsoleMode(handle, mode & ~ENABLE_VIRTUAL_TERMINAL_PROCESSING);
#endif
}

void Write(std::uint32_t level, const char* message) noexcept
{
    if (!g_CoreConfig.LoggingEnabled())
        return;

    const auto* tag = rs_plugin_log_tag();
    const std::string_view text = message ? message : "<null>";
    std::unique_lock lock(g_Mutex);
    if (!g_Files)
    {
        lock.unlock();
        Console(level, text, tag);
        return;
    }

    const auto mode = g_CoreConfig.LoggingMode();
    auto line = PlainText(Tagged(tag ? tag : PLUGIN_NAME, text));
    if (level == LOG_WARN)
        line.insert(0, "[WARN] ");

    if (mode == LogMode::Game && level != LOG_ERROR)
    {
        line.push_back('\n');
        if (g_GameThread)
        {
            lock.unlock();
            g_pEngineServer->LogPrint(line.c_str());
            return;
        }

        const auto used = g_QueuedGameBytes.load(std::memory_order_relaxed);
        const auto cost = sizeof(std::string) + line.capacity() + 1;
        if (cost <= kMaxQueuedGameBytes - used)
        {
            g_QueuedGameLines.push_back(std::move(line));
            g_QueuedGameBytes.store(used + cost, std::memory_order_relaxed);
            return;
        }

        lock.unlock();
        Console(level, text, tag);
        return;
    }

    const auto journal = level == LOG_ERROR ? Journal::Error : Journal::Normal;
    JournalOutput output;
    std::string prefix;
    try
    {
        prefix = g_Files->Write(LocalTime(), journal, line, output);
        g_FileErrorReported = false;
    }
    catch (const std::exception& error)
    {
        if (!std::exchange(g_FileErrorReported, true))
            output.AddDiagnostic(error.what());
    }
    SaveDiagnostic(output);
    lock.unlock();
    PrintJournalOutput(output);
    // A failed write always reaches the console, even when file echo is disabled.
    if (prefix.empty() || g_ConsoleEcho.load(std::memory_order_relaxed))
        Console(level, text, tag, prefix);
}

void LogAction(int32_t client, int32_t target, const char* message)
{
    if (!g_GameThread || !message)
        return;

    using Callback = int32_t (*)(uintptr_t, const char*, int32_t, int32_t, const char*);
    const auto source = rs_plugin_get_active();
    const auto* plugin = rs_plugin_log_tag();
    const auto result = RSDispatchHook<Callback>(LISTENER_ON_LOG_ACTION, source, plugin ? plugin : "", client, target, message);
    if (result < HOOK_HANDLED)
        Write(LOG_INFO, message);
}

bool BlockGameLog(const char* message)
{
    if (!g_GameThread || g_InGameLog || !message)
        return false;

    const CAutoPushPop<bool> dispatching(g_InGameLog, true);
    return RSDispatchHook<int32_t (*)(const char*)>(LISTENER_ON_GAME_LOG, message) >= HOOK_HANDLED;
}

bool WriteFile(const char* path, const char* message, bool tagged) noexcept
{
    if (!path || !message)
        return false;
    if (!g_CoreConfig.LoggingEnabled())
        return true;

    const char* plugin = rs_plugin_log_tag();
    const char* tag = tagged ? plugin : nullptr;
    std::string prefix;
    try
    {
        std::lock_guard lock(g_Mutex);
        if (!g_Files || !plugin)
            return false;

        prefix = g_Files->WriteNamed(LocalTime(), plugin, path, PlainText(Tagged(tag, message)));
    }
    catch (const std::exception& error)
    {
        Console(LOG_ERROR, error.what());
        return false;
    }

    if (g_ConsoleEcho.load(std::memory_order_relaxed))
        Console(LOG_INFO, message, tag, prefix);
    return true;
}

}  // namespace source2rust::logger
