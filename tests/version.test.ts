import { describe, it, expect } from 'vitest';
import { VersionManager } from '../src/version.js';

describe('VersionManager', () => {
  describe('compareVersions', () => {
    it('should return 1 when v1 > v2', () => {
      expect(VersionManager.compareVersions('2.0.7', '2.0.6')).toBe(1);
      expect(VersionManager.compareVersions('2.1.0', '2.0.9')).toBe(1);
      expect(VersionManager.compareVersions('3.0.0', '2.9.9')).toBe(1);
    });

    it('should return -1 when v1 < v2', () => {
      expect(VersionManager.compareVersions('2.0.6', '2.0.7')).toBe(-1);
      expect(VersionManager.compareVersions('2.0.9', '2.1.0')).toBe(-1);
      expect(VersionManager.compareVersions('2.9.9', '3.0.0')).toBe(-1);
    });

    it('should return 0 when v1 === v2', () => {
      expect(VersionManager.compareVersions('2.0.7', '2.0.7')).toBe(0);
      expect(VersionManager.compareVersions('1.0.0', '1.0.0')).toBe(0);
    });

    it('should handle different version lengths', () => {
      expect(VersionManager.compareVersions('1.0', '1.0.0')).toBe(0);
      expect(VersionManager.compareVersions('1.0.0', '1.0')).toBe(0);
      expect(VersionManager.compareVersions('1.0.1', '1.0')).toBe(1);
      expect(VersionManager.compareVersions('1.0', '1.0.1')).toBe(-1);
    });

    it('should handle major version differences', () => {
      expect(VersionManager.compareVersions('10.0.0', '9.9.9')).toBe(1);
      expect(VersionManager.compareVersions('2.0.0', '1.999.999')).toBe(1);
    });
  });
});

describe('VersionManager.parseV2Notice', () => {
  it('uses the remote date and message when valid', () => {
    expect(VersionManager.parseV2Notice({ sunsetDate: '2027-01-15', message: 'Hi' })).toEqual({
      sunsetDate: '2027-01-15',
      message: 'Hi',
    });
  });

  it('has no built-in date: missing or malformed input means no notice', () => {
    for (const bad of [null, 'x', {}, { sunsetDate: null }, { sunsetDate: '18/12/2026' }, { sunsetDate: 20261218 }]) {
      expect(VersionManager.parseV2Notice(bad)).toBeNull();
    }
  });

  it('keeps a message without a date, and a date without a message', () => {
    expect(VersionManager.parseV2Notice({ sunsetDate: null, message: 'Hi' })).toEqual({ sunsetDate: null, message: 'Hi' });
    expect(VersionManager.parseV2Notice({ sunsetDate: '2027-01-15' })).toEqual({ sunsetDate: '2027-01-15', message: null });
  });

  it('strips terminal control characters and caps the message', () => {
    const notice = VersionManager.parseV2Notice({ message: '\u001b[31mred\u001b[0m' + 'a'.repeat(600) });
    expect(notice?.message).toBe('[31mred[0m' + 'a'.repeat(490));
    expect(VersionManager.parseV2Notice({ message: '  \u0007 ' })).toBeNull();
  });
});
