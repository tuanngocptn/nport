import { describe, it, expect, vi, afterEach } from 'vitest';
import { UI } from '../src/ui.js';

describe('UI.displayV2Notice', () => {
  afterEach(() => vi.restoreAllMocks());

  const printed = (today: string, notice: Parameters<typeof UI.displayV2Notice>[0] = { sunsetDate: '2026-12-18', message: null }): string => {
    const log = vi.spyOn(console, 'log').mockImplementation(() => {});
    UI.displayV2Notice(notice, today);
    return log.mock.calls.flat().join('\n');
  };

  it('prints nothing without a notice', () => {
    expect(printed('2026-12-17', null)).toBe('');
  });

  it('prints a message alone when there is no date', () => {
    const out = printed('2026-12-17', { sunsetDate: null, message: 'Hello' });
    expect(out).toContain('Hello');
    expect(out).not.toContain('v3 is coming');
  });

  it('announces the upcoming date before the sunset', () => {
    expect(printed('2026-12-17')).toContain('v3 is coming on 2026-12-18');
  });

  it('says v2 is retired from the sunset day on', () => {
    expect(printed('2026-12-18')).toContain('retired on 2026-12-18');
    expect(printed('2027-03-01')).toContain('retired on 2026-12-18');
  });
});
