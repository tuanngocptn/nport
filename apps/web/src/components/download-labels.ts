import type { Locale } from "../content/i18n"
import { t } from "../content/i18n"

/**
 * The download button's words, translated on the server and handed to `downloads.tsx` as a prop, so
 * the translation table never reaches the browser. `{os}`, `{build}` and `{manager}` are filled there.
 */
export function downloadLabels(locale: Locale) {
  return {
    installWith: t(locale, "Install with {manager}"),
    copied: t(locale, "Copied"),
    downloadFor: t(locale, "Download for {os}"),
    otherDownloads: t(locale, "Other downloads"),
    copyCommand: t(locale, "Copy command"),
    desktopApp: t(locale, "Desktop app"),
    appCaption: t(locale, "Desktop app for {os} on {build}"),
    cliCaption: t(locale, "The command-line tool for {os}, from {manager}"),
    allCommands: t(locale, "all commands"),
    downloadBinary: t(locale, "download the binary"),
  }
}

export type DownloadLabels = ReturnType<typeof downloadLabels>
