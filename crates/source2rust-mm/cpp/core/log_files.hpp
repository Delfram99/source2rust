#pragma once

#include "core_config.hpp"

#include <ctime>
#include <filesystem>
#include <fstream>
#include <string>
#include <string_view>

namespace source2rust::logger
{

enum class Journal
{
    Normal,
    Error,
};

struct JournalOutput
{
    std::string closedSessions;
    std::string diagnostic;

    void AddDiagnostic(std::string_view message);
};

class LogFiles
{
public:
    LogFiles(const std::filesystem::path& gameDirectory, LogMode mode, std::string version, std::string timeFormat);
    bool MapStart(const std::tm& time, std::string_view map, JournalOutput& output);
    void Close(const std::tm& time, JournalOutput& output);
    std::string Write(const std::tm& time, Journal journal, std::string_view text, JournalOutput& output);
    std::string WriteNamed(const std::tm& time, std::string_view plugin, std::string_view path, std::string_view text);
    void WriteFatal(const std::tm& time, std::string_view message) const;

private:
    struct Session
    {
        std::filesystem::path path;
        std::ofstream file;

        void Close(const std::string& prefix, std::string_view message, JournalOutput& output);
    };

    void Rotate(const std::string& date, const std::string& prefix, bool mapChange, JournalOutput& output);
    std::string Prefix(const std::tm& time) const;

    std::filesystem::path m_Directory;
    std::filesystem::path m_FatalFile;
    LogMode m_Mode;
    std::string m_Version;
    std::string m_TimeFormat;
    std::string m_Date;
    std::string m_Map;
    std::string m_MapDate;
    Session m_NormalFile;
    Session m_ErrorFile;
};

}  // namespace source2rust::logger
