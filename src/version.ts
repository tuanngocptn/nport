import axios from 'axios';
import type { UpdateCheckResult, NpmPackageInfo, V2Notice } from './types/index.js';
import { CONFIG } from './config.js';
import { V2_NOTICE_URL } from './constants.js';
import { analytics } from './analytics.js';

/**
 * Version Manager
 * 
 * Handles version checking and update notifications.
 */
export class VersionManager {
  /**
   * Checks the npm registry for available updates.
   */
  static async checkForUpdates(): Promise<UpdateCheckResult | null> {
    try {
      const response = await axios.get<NpmPackageInfo>(
        `https://registry.npmjs.org/${CONFIG.PACKAGE_NAME}/latest`,
        { timeout: CONFIG.UPDATE_CHECK_TIMEOUT }
      );

      const latestVersion = response.data.version;
      const shouldUpdate = this.compareVersions(latestVersion, CONFIG.CURRENT_VERSION) > 0;

      if (shouldUpdate) {
        analytics.trackUpdateAvailable(CONFIG.CURRENT_VERSION, latestVersion);
      }

      return {
        current: CONFIG.CURRENT_VERSION,
        latest: latestVersion,
        shouldUpdate,
      };
    } catch {
      return null;
    }
  }

  /**
   * Fetches the v2 end-of-life notice. Never fails: null when it can't be fetched or says nothing.
   */
  static async fetchV2Notice(): Promise<V2Notice | null> {
    try {
      const { data } = await axios.get<unknown>(V2_NOTICE_URL, { timeout: CONFIG.UPDATE_CHECK_TIMEOUT });
      return this.parseV2Notice(data);
    } catch {
      return null;
    }
  }

  /**
   * Validates remote notice JSON. It is printed to a terminal, so control characters are stripped.
   */
  static parseV2Notice(data: unknown): V2Notice | null {
    const raw = (data && typeof data === 'object' ? data : {}) as Record<string, unknown>;
    const sunsetDate =
      typeof raw.sunsetDate === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(raw.sunsetDate)
        ? raw.sunsetDate
        : null;
    const message =
      typeof raw.message === 'string'
        ? raw.message.replace(/[\x00-\x09\x0b-\x1f\x7f-\x9f]/g, '').trim().slice(0, 500) || null
        : null;
    return sunsetDate || message ? { sunsetDate, message } : null;
  }

  /**
   * Compares two semantic version strings.
   */
  static compareVersions(v1: string, v2: string): number {
    const parts1 = v1.split('.').map(Number);
    const parts2 = v2.split('.').map(Number);
    const maxLength = Math.max(parts1.length, parts2.length);

    for (let i = 0; i < maxLength; i++) {
      const part1 = parts1[i] || 0;
      const part2 = parts2[i] || 0;

      if (part1 > part2) return 1;
      if (part1 < part2) return -1;
    }

    return 0;
  }
}
