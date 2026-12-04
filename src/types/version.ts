/**
 * Version-related type definitions
 */

/**
 * Result of checking for updates
 */
export interface UpdateCheckResult {
  /** Currently installed version */
  current: string;
  /** Latest version available on npm */
  latest: string;
  /** True if latest > current */
  shouldUpdate: boolean;
}

/**
 * v2 end-of-life notice, fetched from V2_NOTICE_URL
 */
export interface V2Notice {
  /** YYYY-MM-DD: v3 launches and v2 stops working. null = no date line */
  sunsetDate: string | null;
  /** Optional extra line shown under the notice */
  message: string | null;
}

/**
 * npm registry package response (partial)
 */
export interface NpmPackageInfo {
  /** Package name */
  name: string;
  /** Latest version */
  version: string;
  /** Package description */
  description?: string;
}
