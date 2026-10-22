/**
 * =============================================================================
 * CS2Fixes
 * Copyright (C) 2023-2026 Source2ZE
 * =============================================================================
 *
 * This program is free software; you can redistribute it and/or modify it under
 * the terms of the GNU General Public License, version 3.0, as published by the
 * Free Software Foundation.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT
 * ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS
 * FOR A PARTICULAR PURPOSE.  See the GNU General Public License for more
 * details.
 *
 * You should have received a copy of the GNU General Public License along with
 * this program.  If not, see <http://www.gnu.org/licenses/>.
 */

// Modified for Source2Rust.

#pragma once
#include <soundflags.h>
#include <mathlib/vector.h>

typedef uint32 SoundEventGuid_t;
struct SndOpEventGuid_t
{
	SoundEventGuid_t m_nGuid;
	uint32 m_hStackHash;
};

#pragma pack(push, 1)
struct StartSoundEventInfo
{
	SndOpEventGuid_t m_nSndOpEventGuid;
	int32 m_nFlags;
	uint64 m_nRecipients;
};
#pragma pack(pop)
static_assert(sizeof(StartSoundEventInfo) == 20); // Ensure alignment change works

struct EmitSound_t
{
	EmitSound_t() :
		m_pSoundName(0),
		m_vecSoundOrigin(),
		m_flVolume(VOL_NORM),
		m_flSoundTime(0.0f),
		m_nForceGuid(0),
		m_nPitch(PITCH_NORM),
		m_nFlags(0)
	{
	}
	const char* m_pSoundName; // 0x0
	Vector m_vecSoundOrigin;  // 0x8
	float m_flVolume;		  // 0x14
	float m_flSoundTime;	  // 0x18
private:
	uint8_t pad_1c[0x4];

public:
	uint32_t m_nForceGuid; // 0x20
private:
	uint8_t pad_24[0x4];

public:
	int16_t m_nPitch; // 0x28
	uint8_t m_nFlags; // 0x2a
}; // Size: 0x2b

