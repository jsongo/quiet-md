-- 匿名使用统计 or 自动检查更新 turned off in the app (src/usage.rs switched_off): how many copies did,
-- counted straight into the day's total. No install id, no row per copy and no time of day, so
-- nothing here can be tied to a copy's app_reports. Each copy sends it at most once per switch.
CREATE TABLE switch_off (
  day TEXT NOT NULL,          -- YYYY-MM-DD, UTC, when it arrived
  switch TEXT NOT NULL,       -- usage, updates
  age TEXT NOT NULL,          -- new (set up less than 7 days ago), old, unknown
  version TEXT NOT NULL,
  os TEXT NOT NULL,           -- macos, windows, linux
  n INTEGER NOT NULL,
  PRIMARY KEY (day, switch, age, version, os)
);
