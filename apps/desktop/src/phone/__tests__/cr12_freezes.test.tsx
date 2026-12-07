// CR12·U4 — the phone's part of the freeze measurement (master_plan_corrections §5 DF4): row
// CR12·C17(a). The report is what the phone sends the Mac as `client_stats` (`stats.ts`).
import { expect, test } from 'vitest';
import { ClientStatsCollector } from '../stats';

test('cr12_c17a_the_report_says_how_long_the_picture_stood_still_on_arrival_and_on_screen', () => {
  const stats = new ClientStatsCollector();
  stats.opened(0);
  for (const at of [0, 100, 600]) stats.received(at);
  for (const at of [0, 100, 650]) stats.drawn(5, at);
  const report = stats.report(1_000, null);
  expect([report.rx_gap_ms_max, report.rx_gaps_400, report.gaps_400]).toEqual([500, 1, 1]);
});
