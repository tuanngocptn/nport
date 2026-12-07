"use client"

import { useEffect, useState } from "react"

import { LINKS } from "../content/site"

/**
 * The body of `/offline`. A client component because the two things it needs only exist in the
 * browser: the port, which the connector puts in the frame's query string, and the visitor's language.
 * The prerendered HTML is the English text with no port, which reads fine without JavaScript.
 */

type Lang = "en" | "vi" | "es"

const LANGS: ReadonlyArray<readonly [Lang, string]> = [
  ["en", "English"],
  ["vi", "Tiếng Việt"],
  ["es", "Español"],
]

const STORAGE_KEY = "nport-offline-lang"

interface Copy {
  badge: string
  title: (addr: string) => string
  lead: (port: string | null) => string
  ownerTitle: string
  steps: (addr: string, port: string | null) => string[]
  visitor: string
  aboutTitle: string
  about: string
  get: string
  docs: string
  language: string
}

const COPY: Record<Lang, Copy> = {
  en: {
    badge: "503 · Local app not responding",
    title: (addr) => `${addr} is not responding`,
    lead: (port) =>
      `The NPort tunnel is still connected, but nothing answered on ${port ? `port ${port}` : "the shared port"} on the machine running nport.`,
    ownerTitle: "If this is your tunnel",
    steps: (addr, port) => [
      "Start your app again, or check its terminal for a crash.",
      `Make sure it listens on ${port ? `port ${port}` : "the port you shared"}: open http://${addr} on that machine.`,
      "Reload this page. The tunnel stays up, so nothing else needs to change.",
    ],
    visitor:
      "Just visiting? The app behind this link is offline for now. Try again in a little while.",
    aboutTitle: "What is NPort?",
    about:
      "NPort gives localhost a public HTTPS URL over Cloudflare's network with one command. No account, no signup.",
    get: "Get NPort",
    docs: "Read the docs",
    language: "Language",
  },
  vi: {
    badge: "503 · App local không phản hồi",
    title: (addr) => `${addr} không phản hồi`,
    lead: (port) =>
      `Tunnel NPort vẫn đang kết nối, nhưng không có gì trả lời ở ${port ? `port ${port}` : "port đã chia sẻ"} trên máy đang chạy nport.`,
    ownerTitle: "Nếu đây là tunnel của bạn",
    steps: (addr, port) => [
      "Bật lại app, hoặc xem terminal của app có bị crash không.",
      `Kiểm tra app có đang lắng nghe ở ${port ? `port ${port}` : "port bạn đã chia sẻ"}: mở http://${addr} trên máy đó.`,
      "Tải lại trang này. Tunnel vẫn giữ nguyên, không cần làm gì thêm.",
    ],
    visitor: "Bạn chỉ ghé xem? App phía sau link này đang tạm offline. Thử lại sau một lát nhé.",
    aboutTitle: "NPort là gì?",
    about:
      "NPort cho localhost một URL HTTPS công khai qua mạng Cloudflare chỉ với một lệnh. Không cần tài khoản, không cần đăng ký.",
    get: "Tải NPort",
    docs: "Đọc tài liệu",
    language: "Ngôn ngữ",
  },
  es: {
    badge: "503 · La app local no responde",
    title: (addr) => `${addr} no responde`,
    lead: (port) =>
      `El tunnel de NPort sigue conectado, pero nada respondió en ${port ? `el puerto ${port}` : "el puerto compartido"} de la máquina que ejecuta nport.`,
    ownerTitle: "Si este tunnel es tuyo",
    steps: (addr, port) => [
      "Vuelve a iniciar tu app o revisa su terminal por si se cerró con un error.",
      `Comprueba que escucha en ${port ? `el puerto ${port}` : "el puerto que compartiste"}: abre http://${addr} en esa máquina.`,
      "Recarga esta página. El tunnel sigue activo, no hace falta cambiar nada más.",
    ],
    visitor:
      "¿Solo estás de visita? La app detrás de este enlace está fuera de línea por ahora. Vuelve a intentarlo en un rato.",
    aboutTitle: "¿Qué es NPort?",
    about:
      "NPort le da a localhost una URL HTTPS pública a través de la red de Cloudflare con un solo comando. Sin cuenta y sin registro.",
    get: "Descargar NPort",
    docs: "Leer la documentación",
    language: "Idioma",
  },
}

function isLang(value: string | null | undefined): value is Lang {
  return value === "en" || value === "vi" || value === "es"
}

/** `?lang=` first, then the visitor's last choice, then the browser's languages, then English. */
function detectLang(query: URLSearchParams): Lang {
  const asked = query.get("lang")
  if (isLang(asked)) return asked
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (isLang(saved)) return saved
  } catch {
    // Storage throws in some private windows; the browser's languages still work.
  }
  for (const tag of navigator.languages) {
    const base = tag.slice(0, 2).toLowerCase()
    if (isLang(base)) return base
  }
  return "en"
}

const LINK = { target: "_blank", rel: "noopener noreferrer" } as const

export function OfflineNotice() {
  const [lang, setLang] = useState<Lang>("en")
  const [port, setPort] = useState<string | null>(null)

  useEffect(() => {
    const query = new URLSearchParams(window.location.search)
    const raw = query.get("port")
    // Rendered as text only, but still checked: it arrives in a URL anyone can edit.
    if (raw !== null && /^\d{1,5}$/.test(raw)) setPort(raw)
    setLang(detectLang(query))
  }, [])

  useEffect(() => {
    document.documentElement.lang = lang
  }, [lang])

  const choose = (next: Lang) => {
    setLang(next)
    try {
      localStorage.setItem(STORAGE_KEY, next)
    } catch {
      // Not remembered, which is fine.
    }
  }

  const copy = COPY[lang]
  const addr = port ? `localhost:${port}` : "localhost"

  return (
    <main className="mx-auto flex max-w-2xl flex-col gap-8 px-6 py-10">
      <div className="flex justify-end">
        <select
          aria-label={copy.language}
          value={lang}
          onChange={(event) => {
            if (isLang(event.target.value)) choose(event.target.value)
          }}
          className="rounded-md border border-hair bg-card px-3 py-1.5 text-xs text-text"
        >
          {LANGS.map(([code, name]) => (
            <option key={code} value={code}>
              {name}
            </option>
          ))}
        </select>
      </div>

      <section
        role="alert"
        className="rounded-lg border border-orange/50 bg-orange/10 px-5 py-6 sm:px-7"
      >
        <p className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wide text-orange uppercase">
          <span aria-hidden="true" className="text-base leading-none">
            ⚠
          </span>
          {copy.badge}
        </p>
        <h1 className="mt-3 font-display text-3xl font-title tracking-tight text-text sm:text-4xl">
          {copy.title(addr)}
        </h1>
        <p className="mt-3 text-text/80">{copy.lead(port)}</p>
      </section>

      <section className="rounded-lg border border-hair bg-card px-5 py-5 sm:px-7">
        <h2 className="font-semibold text-text">{copy.ownerTitle}</h2>
        <ol className="mt-3 list-decimal space-y-2 pl-5 text-sm text-muted">
          {copy.steps(addr, port).map((step) => (
            <li key={step}>{step}</li>
          ))}
        </ol>
      </section>

      <p className="text-sm text-muted">{copy.visitor}</p>

      <section className="border-t border-hair pt-8">
        <h2 className="font-semibold text-text">{copy.aboutTitle}</h2>
        <p className="mt-2 text-muted">{copy.about}</p>
        <div className="mt-5 flex flex-wrap gap-3 text-sm">
          <a
            href="/"
            {...LINK}
            className="rounded-pill bg-linear-to-b from-green-hi to-green-lo px-4 py-2 font-semibold text-on-accent shadow-green"
          >
            {copy.get}
          </a>
          <a
            href="/docs"
            {...LINK}
            className="rounded-pill border border-hair bg-card px-4 py-2 text-text hover:bg-chip"
          >
            {copy.docs}
          </a>
          <a
            href={LINKS.github}
            {...LINK}
            className="rounded-pill border border-hair bg-card px-4 py-2 text-text hover:bg-chip"
          >
            GitHub
          </a>
          {/* The navbar's coffee pill. The name is the service's brand, so it is not translated. */}
          <a
            href={LINKS.coffee}
            {...LINK}
            className="flex items-center gap-[7px] rounded-pill bg-coffee py-[7px] pr-4 pl-3 text-coffee-ink shadow-coffee-pill transition-transform duration-200 ease-np hover:-translate-y-px"
          >
            <img src="/buy-me-a-coffee.png" alt="" width={13} height={19} className="shrink-0" />
            <span className="font-coffee text-[22px] leading-none">Buy me a coffee</span>
          </a>
        </div>
      </section>
    </main>
  )
}
