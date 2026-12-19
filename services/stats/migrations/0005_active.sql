-- Active copies the Brave way (src/update.rs active_ping; README "Active users"): the active.* metrics
-- summed over platforms. dau: copies seen that day. wau / mau: the first-in-week / first-in-month
-- pings summed over the ISO week (Monday on) and the calendar month up to that day, so the last
-- day of a week or month holds its total.
CREATE VIEW active_daily AS
SELECT d.day,
  (SELECT COALESCE(SUM(value), 0) FROM metrics WHERE metric = 'active.daily' AND day = d.day) AS dau,
  (SELECT COALESCE(SUM(value), 0) FROM metrics WHERE metric = 'active.weekly'
     AND day BETWEEN date(d.day, '-' || ((CAST(strftime('%w', d.day) AS INTEGER) + 6) % 7) || ' days') AND d.day) AS wau,
  (SELECT COALESCE(SUM(value), 0) FROM metrics WHERE metric = 'active.monthly'
     AND day BETWEEN date(d.day, 'start of month') AND d.day) AS mau
FROM (SELECT DISTINCT day FROM metrics WHERE metric LIKE 'active.%') d;
