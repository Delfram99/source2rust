#include "log_files.hpp"

#include <cerrno>
#include <cstdio>
#include <fstream>
#include <iomanip>
#include <sstream>
#include <stdexcept>
#include <string>
#include <system_error>
#include <utility>

namespace source2rust::logger
{
namespace
{

std::string PathText(const std::filesystem::path& path)
{
    const auto text = path.u8string();
    return {text.begin(), text.end()};
}

std::string FormatTime(const std::tm& time, const char* format)
{
    char buffer[256];
    if (std::strftime(buffer, sizeof(buffer), format, &time))
        return buffer;

    std::ostringstream result;
    result << std::put_time(&time, format);
    return result.str();
}

void Append(std::ofstream& file, const std::filesystem::path& path, std::string_view lines, bool close)
{
    if (!file.is_open())
    {
        file.open(path, std::ios::app);
        if (!file)
        {
            std::filesystem::create_directories(path.parent_path());
            file.open(path, std::ios::app);
        }
    }

    file << lines;
    if (close)
        file.close();
    else
        file.flush();
    if (!file)
    {
        if (file.is_open())
            file.close();
        throw std::runtime_error("could not append to " + PathText(path));
    }
}

void Append(const std::filesystem::path& path, std::string_view lines)
{
    std::ofstream file;
    Append(file, path, lines, true);
}

std::filesystem::path NewMapFile(const std::filesystem::path& directory, const std::string& date)
{
    std::filesystem::create_directories(directory);
    for (unsigned int index = 0;; ++index)
    {
        auto path = directory / ("L" + date + std::to_string(index) + ".log");
#ifdef _WIN32
        std::FILE* file = nullptr;
        const auto openError = _wfopen_s(&file, path.c_str(), L"wx");
#else
        auto* file = std::fopen(path.c_str(), "wx");
        const auto openError = errno;
#endif
        if (file)
        {
            std::fclose(file);
            return path;
        }
        if (openError != EEXIST)
            throw std::filesystem::filesystem_error("could not create map log", path, std::error_code(openError, std::generic_category()));
    }
}

}  // namespace

void JournalOutput::AddDiagnostic(std::string_view message)
{
    if (!diagnostic.empty())
        diagnostic += '\n';
    diagnostic += message;
}

LogFiles::LogFiles(const std::filesystem::path& gameDirectory, LogMode mode, std::string version, std::string timeFormat)
    : m_Directory(gameDirectory / "addons/source2rust/logs"),
      m_FatalFile(gameDirectory / "source2rust_fatal.log"),
      m_Mode(mode),
      m_Version(std::move(version)),
      m_TimeFormat(std::move(timeFormat))
{
}

std::string LogFiles::Prefix(const std::tm& time) const
{
    return "L " + FormatTime(time, m_TimeFormat.c_str()) + ": ";
}

void LogFiles::Session::Close(const std::string& prefix, std::string_view message, JournalOutput& output)
{
    if (path.empty())
        return;
    const auto line = prefix + std::string(message) + '\n';
    try
    {
        Append(file, std::exchange(path, {}), line, true);
        output.closedSessions += line;
    }
    catch (const std::exception& error)
    {
        output.AddDiagnostic(error.what());
    }
}

void LogFiles::Rotate(const std::string& date, const std::string& prefix, bool mapChange, JournalOutput& output)
{
    if (m_Date == date && !mapChange)
        return;

    if (m_Mode == LogMode::Map ? mapChange && !m_MapDate.empty() : m_Date != date)
        m_NormalFile.Close(prefix, "Log file closed.", output);
    m_ErrorFile.Close(prefix, "Error log file session closed.", output);
    m_Date = date;
}

bool LogFiles::MapStart(const std::tm& time, std::string_view map, JournalOutput& output)
{
    const auto date = FormatTime(time, "%Y%m%d");
    const bool announce = m_Mode != LogMode::Map && date == m_Date;
    Rotate(date, Prefix(time), true, output);
    m_MapDate = date;
    m_Map = map;
    return announce;
}

void LogFiles::Close(const std::tm& time, JournalOutput& output)
{
    const auto prefix = Prefix(time);
    m_NormalFile.Close(prefix, "Log file closed.", output);
    m_ErrorFile.Close(prefix, "Error log file session closed.", output);
}

std::string LogFiles::Write(const std::tm& time, Journal journal, std::string_view text, JournalOutput& output)
{
    const auto prefix = Prefix(time);
    Rotate(FormatTime(time, "%Y%m%d"), prefix, false, output);

    auto& active = journal == Journal::Error ? m_ErrorFile : m_NormalFile;
    const auto line = prefix + std::string(text) + '\n';
    if (!active.path.empty())
    {
        Append(active.file, active.path, line, false);
        return prefix;
    }

    std::filesystem::path path;
    std::string header;
    if (journal == Journal::Error)
    {
        path = m_Directory / ("errors_" + m_Date + ".log");
        header = prefix + "Source2Rust error session started\n" + prefix + "Info (map \"" + m_Map + "\") (file \"" + PathText(path) + "\")\n";
    }
    else
    {
        path = m_Mode == LogMode::Map ? NewMapFile(m_Directory, m_MapDate.empty() ? m_Date : m_MapDate) : m_Directory / ("L" + m_Date + ".log");
        header = prefix + "Source2Rust log file session started (file \"" + PathText(path) + "\") (Version \"" + m_Version + "\")\n";
    }

    Append(active.file, path, header + line, false);
    active.path = std::move(path);
    return prefix;
}

void LogFiles::WriteFatal(const std::tm& time, std::string_view message) const
{
    Append(m_FatalFile, Prefix(time) + std::string(message) + '\n');
}

std::string LogFiles::WriteNamed(const std::tm& time, std::string_view plugin, std::string_view name, std::string_view text)
{
    std::filesystem::path owner(std::u8string(plugin.begin(), plugin.end()));
    if (owner.empty() || owner.has_root_path() || !owner.has_extension())
        throw std::invalid_argument("expected an active plugin library");
    owner.replace_extension();
    const std::filesystem::path relative(std::u8string(name.begin(), name.end()));
    if (relative.empty() || !relative.has_filename() || relative.has_root_path() || name.find_first_of("\\:") != name.npos)
        throw std::invalid_argument("expected a relative log file path");

    auto path = m_Directory;
    for (const auto& part : owner / relative)
    {
        const auto& component = part.native();
        if (component.back() == '.' || component.back() == ' ')
            throw std::invalid_argument("invalid log path component");
        path /= part;
        const auto status = std::filesystem::symlink_status(path);
        if (std::filesystem::exists(status) && !std::filesystem::is_directory(status) && !std::filesystem::is_regular_file(status))
            throw std::invalid_argument("expected a regular log file or directory");
    }

    const auto prefix = Prefix(time);
    Append(path, prefix + std::string(text) + '\n');
    return prefix;
}

}  // namespace source2rust::logger
