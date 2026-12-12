export type BotSeries = {
  label: string;
  readings: { low: number; median: number; high: number }[];
};

// Keep the Linux measurements in KiB and convert to MiB for display.
function rss(low: number, median: number, high: number) {
  return { low: low / 1024, median: median / 1024, high: high / 1024 };
}

// Empty, 30 bots, then 5 and 30 seconds after the last bot left.
export const botSeries: BotSeries[] = [
  {
    label: 'CS2 only',
    readings: [
      rss(890968, 895610, 901940),
      rss(1084408, 1109908, 1115380),
      rss(1046280, 1082570, 1113980),
      rss(1044852, 1050410, 1119240),
    ],
  },
  {
    label: 'CS2 + Metamod',
    readings: [
      rss(887984, 892092, 903756),
      rss(1075788, 1112906, 1128136),
      rss(1076308, 1099514, 1117884),
      rss(1080928, 1099522, 1117884),
    ],
  },
  {
    label: 'CS2 + Metamod + Source2Rust',
    readings: [
      rss(891296, 899150, 902556),
      rss(1083888, 1090832, 1105276),
      rss(1045276, 1061774, 1107248),
      rss(1051612, 1064728, 1111868),
    ],
  },
  {
    label: 'CS2 + Metamod + Source2Rust (Sys installed, unused)',
    readings: [
      rss(899660, 902506, 911208),
      rss(1091772, 1110728, 1138552),
      rss(1090184, 1109844, 1131912),
      rss(1059028, 1104342, 1117336),
    ],
  },
];

// RSS changes from baseline after 30 seconds for each pair of servers.
export const firstSysPairs = [
  { idle: 28, connected: 4256 },
  { idle: -3040, connected: 4304 },
  { idle: 28, connected: 4256 },
  { idle: 24, connected: -16148 },
].map(({ idle, connected }, index) => ({
  run: String(index + 1),
  idle: idle / 1024,
  connected: connected / 1024,
  difference: (connected - idle) / 1024,
}));
