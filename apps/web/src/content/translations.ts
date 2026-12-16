/**
 * The site in VN Viber, plain Vietnamese and Spanish, keyed by the English sentence (`i18n.ts`).
 *
 * `vibe` is the voice NPort launched with and what a Vietnamese browser gets (ADR-0103): the same facts
 * as `vi`, said like a friend would. Commands, hostnames and flags are never translated.
 * Each value is written from the meaning, not from the English line (ADR-0109, `.claude/DESIGN.md` §8).
 * `i18n.test.ts` fails on a missing key, an unused one, or a dropped `{placeholder}`.
 */

import { REFERENCE as ES_REFERENCE } from "./reference/es"
import { REFERENCE as VI_REFERENCE } from "./reference/vi"
import { REFERENCE as VIBE_REFERENCE } from "./reference/vibe"

type Table = Readonly<Record<string, string>>

const vibe: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Copy",
  Arguments: "Argument",
  Options: "Option",
  Flag: "Flag",
  "What it does": "Làm gì",
  "built in": "có sẵn",
  "Getting started": "Vào việc",
  Install: "Cài đặt",
  Configuration: "Cấu hình",
  Troubleshooting: "Toang thì xem đây",
  "AI assistants": "Trợ lý AI",
  "Run your own server (node)": "Tự chạy server (node)",
  "CLI reference": "Tra cứu CLI",
  "Every error code NPort can return or raise, what causes it and how to fix it.":
    "Tất cả error code của NPort: vì sao bị và sửa sao.",
  "Every error NPort reports comes with one of these codes. Check the code, not the message, because messages are translated and can change.":
    "Lỗi nào NPort báo ra cũng có một code trong list này. Code của bạn check code thôi, đừng check message, vì message được dịch và có thể đổi.",
  "From the server": "Từ server",
  "{count} codes. These come over the network with an HTTP status.":
    "{count} code. Mấy lỗi này đi qua mạng, có kèm HTTP status.",
  "From your machine": "Từ máy bạn",
  "{count} codes. nport raises these on your machine, and they never go over the network.":
    "{count} code. nport báo ngay trên máy bạn, không có gì đi qua mạng.",
  "All error codes": "Xem hết error code",
  Origin: "Từ đâu ra",
  Server: "Server",
  "On your machine": "Ngay trên máy bạn",
  Retry: "Thử lại",
  "Worth retrying": "Thử lại được",
  "Retrying won't help": "Thử lại cũng vậy",
  "What happened": "Chuyện gì vậy",
  "What to do": "Giờ làm sao",
  "Extra fields on this error": "Lỗi này kèm thêm field gì",
  "Where this comes from": "Lỗi này ở đâu ra",
  "The control plane sent this in an error envelope. Check `error.code` in your code, not `error.message`, because messages are translated and can change.":
    "Lỗi này do control plane gửi về trong error envelope. Code của bạn nên check `error.code`, đừng check `error.message`, vì message được dịch và có thể đổi.",
  "`nport` raised this on your machine. Nothing went over the network, so there's no request to retry and no `requestId` to quote.":
    "Lỗi này do `nport` báo ngay trên máy bạn, chưa có gì đi qua mạng. Nên không có request nào để thử lại, cũng không có `requestId` để báo.",

  // Navbar, footer, chrome
  "How it works": "Chạy sao",
  Features: "Tính năng",
  "vs ngrok": "So với ngrok",
  Docs: "Docs",
  Download: "Tải về",
  Language: "Ngôn ngữ",
  "Gives localhost a public URL through Cloudflare's edge.":
    "Cho localhost một URL public qua edge của Cloudflare.",
  "Powered by Cloudflare": "Chạy trên Cloudflare",
  Product: "Sản phẩm",
  "Error codes": "Error code",
  Project: "Dự án",
  "Report an issue": "Báo lỗi",
  Support: "Ủng hộ",
  "No paid tier. Coffees cover the server bill.": "Không có gói trả phí, tiền cà phê nuôi server.",
  "Created by Nick (Ngoc Pham)": "Nick (Phạm Ngọc) làm ra",
  "Made with ❤️ in Vietnam": "Làm ở Việt Nam, bằng cả ❤️",

  // Hero: one sentence split over two lines, in this language's own order
  "Put localhost online": "Một lệnh,",
  "with one command.": "localhost lên sóng.",
  "Pick a subdomain and your local server gets a public URL, with HTTPS set up for you. There's no signup. You can also run the backend on your own Cloudflare account instead of the shared one.":
    "Chọn subdomain xong là server trên máy có URL public, HTTPS có sẵn luôn. Khỏi đăng ký. Không thích xài chung thì tự chạy backend trên Cloudflare account của mình.",
  "For macOS, Windows and Linux, on x64 and ARM.":
    "Có bản cho macOS, Windows, Linux, máy x64 hay ARM đều chạy.",

  // Download button
  "Install with {manager}": "Cài bằng {manager}",
  Copied: "Copy rồi",
  "Download for {os}": "Tải cho {os}",
  "Other downloads": "Bản khác",
  "Copy command": "Copy lệnh",
  "Desktop app": "App desktop",
  "Desktop app for {os} on {build}": "App desktop cho {os}, bản {build}",
  "The CLI for {os}, installed with {manager}": "CLI cho {os}, cài bằng {manager}",
  "all commands": "xem hết lệnh",
  "download the binary": "tải binary",

  // Live demo
  "A working demo of the NPort desktop app": "Demo app desktop NPort, chạy thật",
  "The desktop app, running in your browser. The servers are live; the tunnels are demo data. Click around.":
    "App desktop chạy ngay trong trình duyệt. Server là thật, còn tunnel là đồ demo. Cứ bấm thử.",

  // How it works
  "From a local port to a public URL in three steps": "Ba bước là port trên máy có link public",
  "Getting a tunnel, in three steps": "Ba bước có tunnel",
  "Pick a port": "Chọn port",
  "Open the app, click New Tunnel and enter the port your dev server is running on.":
    "Vào app, bấm Mở tunnel mới rồi gõ port mà dev server đang chạy.",
  "Name your URL": "Đặt tên cho link",
  "Choose a subdomain nobody else is using, like `myapp.nport.link`. It stays yours for the session.":
    "Lấy một subdomain chưa ai xài, kiểu `myapp.nport.link`. Cả phiên đó nó là của bạn.",
  "Share it": "Quăng link",
  "Copy the link and send it to whoever needs it. It works over HTTPS as soon as the tunnel is up.":
    "Copy link quăng cho ai cần. Tunnel lên là link chạy HTTPS liền.",
  "How a request reaches your machine": "Đường request chạy về máy bạn",
  Internet: "Internet",
  "anyone with the link": "ai có link là vào",
  "Cloudflare Edge": "Cloudflare Edge",
  "330+ cities": "hơn 330 thành phố",
  "Cloudflare Tunnel": "Cloudflare Tunnel",
  "encrypted connection": "kết nối mã hoá",
  "Your machine": "Máy bạn",
  ":3000": ":3000",

  // Features
  "What NPort does": "NPort có gì",
  "Custom subdomains": "Subdomain tự đặt",
  "Choose any subdomain that isn't taken. There's no paid tier for picking your own name.":
    "Thích tên gì chọn tên đó, miễn chưa ai lấy. Không phải trả tiền mới được đặt tên.",
  "Bring your own backend": "Xài backend của riêng mình",
  "Deploy the backend as a Worker on your own Cloudflare account and point NPort at it. Your tunnels then don't touch the shared backend.":
    "Deploy backend thành Worker trên Cloudflare account của bạn rồi trỏ NPort vào. Từ đó tunnel của bạn không đụng tới backend chung nữa.",
  "Automatic HTTPS": "HTTPS có sẵn",
  "Cloudflare's edge handles TLS, so every URL is HTTPS. WebSockets and Server-Sent Events work too.":
    "Edge của Cloudflare lo phần TLS, nên URL nào cũng HTTPS. WebSocket với Server-Sent Events cũng chạy luôn.",
  "Three tunnels at once": "3 tunnel một lúc",
  "Keep up to three tunnels open at the same time, for example your app and a webhook receiver.":
    "Mở được tới ba tunnel cùng lúc, kiểu một cái cho app, một cái hứng webhook.",
  "No signup": "Khỏi đăng ký",
  "You don't create an account or copy an API key, and there's no dashboard. Abuse limits work without knowing who you are.":
    "Không cần tạo tài khoản hay lấy API key, cũng chẳng có dashboard nào. Phần chặn lạm dụng chạy mà không cần biết bạn là ai.",
  "Desktop app and CLI": "App desktop với CLI",
  "Both run on macOS, Windows and Linux, on x64 and ARM.":
    "Cả hai chạy trên macOS, Windows, Linux, x64 hay ARM đều được.",

  // Compare
  Comparison: "So kè",
  "NPort vs ngrok": "NPort vs ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "So NPort với ngrok: giá, subdomain, tài khoản, số tunnel cùng lúc và self-hosting.",
  Feature: "Tính năng",
  Price: "Giá",
  Free: "Free",
  "Limited free tier": "Free nhưng có giới hạn",
  Always: "Luôn có",
  "Paid only": "Phải trả tiền",
  "Account required": "Phải có tài khoản",
  No: "Không",
  Yes: "Có",
  "Concurrent tunnels": "Số tunnel cùng lúc",
  "3": "3",
  "3 on free": "3 nếu xài free",
  "Self-hostable backend": "Tự host backend",
  "Paid tiers": "Gói trả phí",
  None: "Không có",
  "Based on ngrok's published free tier. If something here is out of date, please open an issue.":
    "Dựa theo gói free ngrok công bố. Thấy chỗ nào cũ rồi thì mở issue giúp nha.",

  // FAQ
  FAQ: "FAQ",
  "Common questions": "Mấy câu hay được hỏi",
  "What is NPort?": "NPort là gì?",
  "NPort gives a server running on your machine a public HTTPS URL. It's a free alternative to ngrok, and it runs on Cloudflare's network instead of servers of its own.":
    "NPort cho server đang chạy trên máy bạn một URL HTTPS public. Nó free, thay được ngrok, và chạy trên mạng của Cloudflare chứ không có server riêng.",
  "Do I need an account?": "Phải tạo tài khoản không?",
  "No. You install it and run it. There's no signup, API key or dashboard, and that won't change. Abuse limits work without knowing who you are.":
    "Không. Cài về là chạy. Đăng ký, API key hay dashboard đều không có, sau này cũng không có. Phần chặn lạm dụng không cần biết bạn là ai.",
  "How do I install it?": "Cài sao?",
  "Download the desktop app from the top of this page. There are builds for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the CLI, run brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux after adding NPort's apt repository. The install page in the docs also covers updating and removing it.":
    "Tải app desktop ở đầu trang này, có bản cho macOS (Apple silicon hoặc Intel), Windows (x64 hoặc ARM64) và Linux (x64 hoặc ARM64). Xài CLI thì macOS chạy brew install tuanngocptn/tap/nport, Windows chạy winget install Tuanngocptn.NPort, còn Linux thêm apt repository của NPort rồi chạy sudo apt install nport. Muốn cập nhật hay gỡ thì xem trang Cài đặt trong docs.",
  "Is HTTPS automatic?": "Có HTTPS sẵn không?",
  "Yes. Cloudflare's edge handles TLS, so every tunnel is HTTPS from the start. You don't manage any certificates.":
    "Có. Edge của Cloudflare lo TLS, tunnel nào mở ra cũng HTTPS sẵn. Khỏi đụng tới cert.",
  "Does it support WebSockets?": "Chạy WebSocket được không?",
  "Yes. WebSocket connections and Server-Sent Events go through the tunnel like normal HTTP requests.":
    "Được. WebSocket với Server-Sent Events đi qua tunnel y như request HTTP thường.",
  "How long does a tunnel last?": "Tunnel sống được bao lâu?",
  "Until the time the server gave it runs out. The server sets that limit and publishes it through its API. The app and nport only show how much time is left. Keeping NPort running holds the tunnel up until then, not longer. After that, start a new one.":
    "Tới khi hết thời gian server cho. Giới hạn đó do server đặt và công bố qua API, app với nport chỉ hiện thời gian còn lại. Cứ để NPort chạy thì tunnel sống tới lúc đó, không hơn. Hết giờ thì mở cái mới.",
  "Can I run it on my own Cloudflare account?": "Chạy trên Cloudflare account của mình được không?",
  "Yes. Deploy the backend Worker to your own account and point nport at it with --backend. Your tunnels then run on your own zone and the logs stay in your account. The shared backend isn't involved.":
    "Được. Deploy backend Worker lên Cloudflare account của bạn rồi trỏ nport vào bằng --backend. Tunnel sẽ chạy trên zone của bạn, log cũng nằm trong account của bạn. Backend chung không dính gì tới nữa.",

  // Closing call to action
  "Free to use, and nothing to sign up for.": "Free, khỏi đăng ký.",
  "If you'd rather not use the shared backend, point NPort at your own Cloudflare Worker.":
    "Không muốn xài backend chung thì trỏ NPort về Cloudflare Worker của bạn.",
  "Star on GitHub": "Thả sao GitHub",
  "NPort has no paid tier.": "NPort không có gói trả phí.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, a coffee helps keep it free for everyone.":
    "Có một dev duy trì NPort và tự móc túi trả tiền server. Nếu nhờ NPort mà bạn cắt được một gói subscription, mời ly cà phê để nó còn free cho mọi người nha.",

  // SEO
  "NPort gives your local dev server a public HTTPS URL. It's a free ngrok alternative that runs on Cloudflare's edge, with custom subdomains and no account.":
    "NPort cho dev server trên máy bạn một URL HTTPS public. Free, thay được ngrok, chạy trên edge của Cloudflare, subdomain tự đặt và khỏi tài khoản.",
  "NPort: a free ngrok alternative for localhost tunnels":
    "NPort: đồ free thay ngrok, mở tunnel cho localhost",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cách cho localhost có URL HTTPS public bằng NPort",
  "Three steps from a local port to a URL anyone can open.":
    "Ba bước, từ port trên máy ra URL ai cũng mở được.",
}

const vi: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Sao chép",
  Arguments: "Argument",
  Options: "Option",
  Flag: "Flag",
  "What it does": "Chức năng",
  "built in": "có sẵn",
  "Getting started": "Bắt đầu",
  Install: "Cài NPort",
  Configuration: "Cấu hình",
  Troubleshooting: "Lỗi thường gặp",
  "AI assistants": "Trợ lý AI",
  "Run your own server (node)": "Tự chạy server (node)",
  "CLI reference": "Tra cứu CLI",
  "Every error code NPort can return or raise, what causes it and how to fix it.":
    "Các error code NPort có thể trả về hoặc báo ra, nguyên nhân và cách sửa.",
  "Every error NPort reports comes with one of these codes. Check the code, not the message, because messages are translated and can change.":
    "Lỗi nào NPort báo cũng kèm một trong các code dưới đây. Hãy kiểm tra code, đừng dựa vào message, vì message được dịch và có thể thay đổi.",
  "From the server": "Từ server",
  "{count} codes. These come over the network with an HTTP status.":
    "{count} code. Các lỗi này đến qua mạng, kèm HTTP status.",
  "From your machine": "Từ máy bạn",
  "{count} codes. nport raises these on your machine, and they never go over the network.":
    "{count} code. nport báo các lỗi này ngay trên máy bạn, chúng không đi qua mạng.",
  "All error codes": "Tất cả error code",
  Origin: "Nơi phát sinh",
  Server: "Server",
  "On your machine": "Trên máy bạn",
  Retry: "Thử lại",
  "Worth retrying": "Nên thử lại",
  "Retrying won't help": "Thử lại cũng không được",
  "What happened": "Chuyện gì đã xảy ra",
  "What to do": "Cách xử lý",
  "Extra fields on this error": "Các field thêm của lỗi này",
  "Where this comes from": "Lỗi này từ đâu ra",
  "The control plane sent this in an error envelope. Check `error.code` in your code, not `error.message`, because messages are translated and can change.":
    "Control plane gửi lỗi này trong một error envelope. Trong code, hãy kiểm tra `error.code` chứ đừng dựa vào `error.message`, vì message được dịch và có thể thay đổi.",
  "`nport` raised this on your machine. Nothing went over the network, so there's no request to retry and no `requestId` to quote.":
    "`nport` báo lỗi này ngay trên máy bạn. Chưa có gì được gửi qua mạng, nên không có request nào để thử lại và cũng không có `requestId` để gửi kèm khi báo lỗi.",

  // Navbar, footer, chrome
  "How it works": "Cách hoạt động",
  Features: "Tính năng",
  "vs ngrok": "So với ngrok",
  Docs: "Tài liệu",
  Download: "Tải về",
  Language: "Ngôn ngữ",
  "Gives localhost a public URL through Cloudflare's edge.":
    "Cho localhost một URL công khai qua edge của Cloudflare.",
  "Powered by Cloudflare": "Chạy trên Cloudflare",
  Product: "Sản phẩm",
  "Error codes": "Error code",
  Project: "Dự án",
  "Report an issue": "Báo lỗi",
  Support: "Ủng hộ",
  "No paid tier. Coffees cover the server bill.":
    "Không có gói trả phí. Tiền cà phê dùng để trả tiền server.",
  "Created by Nick (Ngoc Pham)": "Tác giả: Nick (Phạm Ngọc)",
  "Made with ❤️ in Vietnam": "Làm tại Việt Nam với ❤️",

  // Hero: one sentence split over two lines
  "Put localhost online": "Đưa localhost lên internet",
  "with one command.": "bằng một lệnh.",
  "Pick a subdomain and your local server gets a public URL, with HTTPS set up for you. There's no signup. You can also run the backend on your own Cloudflare account instead of the shared one.":
    "Chọn một subdomain, server trên máy bạn sẽ có URL công khai với HTTPS cài sẵn. Không cần đăng ký. Bạn cũng có thể chạy backend trên Cloudflare account của mình thay vì dùng backend chung.",
  "For macOS, Windows and Linux, on x64 and ARM.":
    "Có bản cho macOS, Windows và Linux, chạy trên x64 và ARM.",

  // Download button
  "Install with {manager}": "Cài bằng {manager}",
  Copied: "Đã sao chép",
  "Download for {os}": "Tải cho {os}",
  "Other downloads": "Bản tải khác",
  "Copy command": "Sao chép lệnh",
  "Desktop app": "Ứng dụng desktop",
  "Desktop app for {os} on {build}": "Ứng dụng desktop cho {os}, bản {build}",
  "The CLI for {os}, installed with {manager}": "CLI cho {os}, cài bằng {manager}",
  "all commands": "tất cả lệnh",
  "download the binary": "tải binary",

  // Live demo
  "A working demo of the NPort desktop app": "Bản demo chạy được của ứng dụng desktop NPort",
  "The desktop app, running in your browser. The servers are live; the tunnels are demo data. Click around.":
    "Đây là ứng dụng desktop chạy ngay trong trình duyệt. Các server là thật, còn tunnel là dữ liệu mẫu. Bạn cứ bấm thử.",

  // How it works
  "From a local port to a public URL in three steps": "Ba bước để port trên máy có URL công khai",
  "Getting a tunnel, in three steps": "Ba bước để có tunnel",
  "Pick a port": "Chọn port",
  "Open the app, click New Tunnel and enter the port your dev server is running on.":
    "Mở ứng dụng, bấm Tunnel mới rồi nhập port mà dev server của bạn đang chạy.",
  "Name your URL": "Đặt tên URL",
  "Choose a subdomain nobody else is using, like `myapp.nport.link`. It stays yours for the session.":
    "Chọn một subdomain chưa ai dùng, ví dụ `myapp.nport.link`. Trong phiên đó, nó là của bạn.",
  "Share it": "Gửi link",
  "Copy the link and send it to whoever needs it. It works over HTTPS as soon as the tunnel is up.":
    "Sao chép link rồi gửi cho người cần. Tunnel vừa chạy là link mở được qua HTTPS.",
  "How a request reaches your machine": "Đường đi của một request tới máy bạn",
  Internet: "Internet",
  "anyone with the link": "ai có link đều mở được",
  "Cloudflare Edge": "Cloudflare Edge",
  "330+ cities": "hơn 330 thành phố",
  "Cloudflare Tunnel": "Cloudflare Tunnel",
  "encrypted connection": "kết nối mã hoá",
  "Your machine": "Máy của bạn",
  ":3000": ":3000",

  // Features
  "What NPort does": "NPort làm được gì",
  "Custom subdomains": "Tự đặt subdomain",
  "Choose any subdomain that isn't taken. There's no paid tier for picking your own name.":
    "Chọn subdomain nào cũng được, miễn là chưa có người dùng. Không cần trả tiền mới được tự đặt tên.",
  "Bring your own backend": "Dùng backend của bạn",
  "Deploy the backend as a Worker on your own Cloudflare account and point NPort at it. Your tunnels then don't touch the shared backend.":
    "Deploy backend thành một Worker trên Cloudflare account của bạn rồi trỏ NPort vào đó. Khi đó tunnel của bạn không đi qua backend chung nữa.",
  "Automatic HTTPS": "HTTPS tự động",
  "Cloudflare's edge handles TLS, so every URL is HTTPS. WebSockets and Server-Sent Events work too.":
    "TLS do edge của Cloudflare xử lý, nên URL nào cũng là HTTPS. WebSocket và Server-Sent Events cũng chạy được.",
  "Three tunnels at once": "Ba tunnel cùng lúc",
  "Keep up to three tunnels open at the same time, for example your app and a webhook receiver.":
    "Mở tối đa ba tunnel cùng lúc, ví dụ một cho app và một để nhận webhook.",
  "No signup": "Không cần đăng ký",
  "You don't create an account or copy an API key, and there's no dashboard. Abuse limits work without knowing who you are.":
    "Bạn không phải tạo tài khoản hay sao chép API key, và cũng không có dashboard. Giới hạn chống lạm dụng hoạt động mà không cần biết bạn là ai.",
  "Desktop app and CLI": "Ứng dụng desktop và CLI",
  "Both run on macOS, Windows and Linux, on x64 and ARM.":
    "Cả hai chạy trên macOS, Windows và Linux, cả x64 lẫn ARM.",

  // Compare
  Comparison: "So sánh",
  "NPort vs ngrok": "NPort và ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "So sánh NPort với ngrok về giá, subdomain, tài khoản, số tunnel cùng lúc và self-hosting.",
  Feature: "Tính năng",
  Price: "Giá",
  Free: "Miễn phí",
  "Limited free tier": "Gói miễn phí có giới hạn",
  Always: "Luôn có",
  "Paid only": "Phải trả phí",
  "Account required": "Cần tài khoản",
  No: "Không",
  Yes: "Có",
  "Concurrent tunnels": "Số tunnel cùng lúc",
  "3": "3",
  "3 on free": "3 ở gói miễn phí",
  "Self-hostable backend": "Tự host được backend",
  "Paid tiers": "Gói trả phí",
  None: "Không có",
  "Based on ngrok's published free tier. If something here is out of date, please open an issue.":
    "Số liệu lấy từ gói miễn phí mà ngrok công bố. Nếu có gì đã cũ, bạn mở giúp một issue.",

  // FAQ
  FAQ: "Hỏi đáp",
  "Common questions": "Câu hỏi thường gặp",
  "What is NPort?": "NPort là gì?",
  "NPort gives a server running on your machine a public HTTPS URL. It's a free alternative to ngrok, and it runs on Cloudflare's network instead of servers of its own.":
    "NPort cho server đang chạy trên máy bạn một URL HTTPS công khai. Nó miễn phí, dùng thay ngrok được, và chạy trên mạng của Cloudflare chứ không dùng server riêng.",
  "Do I need an account?": "Có cần tài khoản không?",
  "No. You install it and run it. There's no signup, API key or dashboard, and that won't change. Abuse limits work without knowing who you are.":
    "Không. Cài xong là chạy. Không có đăng ký, API key hay dashboard, và sau này cũng vậy. Giới hạn chống lạm dụng hoạt động mà không cần biết bạn là ai.",
  "How do I install it?": "Cài đặt thế nào?",
  "Download the desktop app from the top of this page. There are builds for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the CLI, run brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux after adding NPort's apt repository. The install page in the docs also covers updating and removing it.":
    "Tải ứng dụng desktop ở đầu trang này. Có bản cho macOS (Apple silicon hoặc Intel), Windows (x64 hoặc ARM64) và Linux (x64 hoặc ARM64). Với CLI: trên macOS chạy brew install tuanngocptn/tap/nport, trên Windows chạy winget install Tuanngocptn.NPort, trên Linux thì thêm apt repository của NPort rồi chạy sudo apt install nport. Trang Cài NPort trong tài liệu có thêm cách cập nhật và gỡ cài đặt.",
  "Is HTTPS automatic?": "HTTPS có tự động không?",
  "Yes. Cloudflare's edge handles TLS, so every tunnel is HTTPS from the start. You don't manage any certificates.":
    "Có. TLS do edge của Cloudflare xử lý, nên tunnel nào cũng có HTTPS ngay từ đầu. Bạn không phải quản lý chứng chỉ nào.",
  "Does it support WebSockets?": "Có hỗ trợ WebSocket không?",
  "Yes. WebSocket connections and Server-Sent Events go through the tunnel like normal HTTP requests.":
    "Có. Kết nối WebSocket và Server-Sent Events đi qua tunnel như request HTTP bình thường.",
  "How long does a tunnel last?": "Một tunnel dùng được bao lâu?",
  "Until the time the server gave it runs out. The server sets that limit and publishes it through its API. The app and nport only show how much time is left. Keeping NPort running holds the tunnel up until then, not longer. After that, start a new one.":
    "Cho đến khi hết thời gian server cấp. Server đặt giới hạn này và công bố qua API của nó. Ứng dụng và nport chỉ hiển thị thời gian còn lại. Để NPort chạy thì tunnel giữ được đến lúc đó, không lâu hơn. Hết thời gian thì mở tunnel mới.",
  "Can I run it on my own Cloudflare account?":
    "Có chạy trên Cloudflare account của mình được không?",
  "Yes. Deploy the backend Worker to your own account and point nport at it with --backend. Your tunnels then run on your own zone and the logs stay in your account. The shared backend isn't involved.":
    "Được. Deploy backend Worker lên Cloudflare account của bạn rồi trỏ nport vào đó bằng --backend. Khi đó tunnel chạy trên zone của bạn và log nằm trong account của bạn. Backend chung không liên quan.",

  // Closing call to action
  "Free to use, and nothing to sign up for.": "Dùng miễn phí, không cần đăng ký.",
  "If you'd rather not use the shared backend, point NPort at your own Cloudflare Worker.":
    "Nếu không muốn dùng backend chung, bạn có thể trỏ NPort tới Cloudflare Worker của mình.",
  "Star on GitHub": "Gắn sao trên GitHub",
  "NPort has no paid tier.": "NPort không có gói trả phí.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, a coffee helps keep it free for everyone.":
    "Một developer duy trì NPort và tự trả tiền server. Nếu NPort giúp bạn bỏ được một gói thuê bao, một ly cà phê sẽ giúp nó tiếp tục miễn phí cho mọi người.",

  // SEO
  "NPort gives your local dev server a public HTTPS URL. It's a free ngrok alternative that runs on Cloudflare's edge, with custom subdomains and no account.":
    "NPort cho dev server trên máy bạn một URL HTTPS công khai. Nó miễn phí, dùng thay ngrok được, chạy trên edge của Cloudflare, cho tự đặt subdomain và không cần tài khoản.",
  "NPort: a free ngrok alternative for localhost tunnels":
    "NPort: thay thế ngrok miễn phí, mở tunnel cho localhost",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cách dùng NPort để localhost có URL HTTPS công khai",
  "Three steps from a local port to a URL anyone can open.":
    "Ba bước để một port trên máy thành URL ai cũng mở được.",
}

const es: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Copiar",
  Arguments: "Arguments",
  Options: "Options",
  Flag: "Flag",
  "What it does": "Qué hace",
  "built in": "incluida",
  "Getting started": "Primeros pasos",
  Install: "Instalación",
  Configuration: "Configuración",
  Troubleshooting: "Solución de problemas",
  "AI assistants": "Asistentes de IA",
  "Run your own server (node)": "Monta tu propio server (node)",
  "CLI reference": "Referencia de la CLI",
  "Every error code NPort can return or raise, what causes it and how to fix it.":
    "Todos los error codes que NPort puede devolver o generar, qué los causa y cómo arreglarlos.",
  "Every error NPort reports comes with one of these codes. Check the code, not the message, because messages are translated and can change.":
    "Cada error que reporta NPort lleva uno de estos error codes. Revisa el code, no el mensaje: los mensajes se traducen y pueden cambiar.",
  "From the server": "Del server",
  "{count} codes. These come over the network with an HTTP status.":
    "{count} codes. Llegan por la red con un HTTP status.",
  "From your machine": "De tu máquina",
  "{count} codes. nport raises these on your machine, and they never go over the network.":
    "{count} codes. nport los genera en tu máquina y nunca salen a la red.",
  "All error codes": "Todos los error codes",
  Origin: "Origen",
  Server: "Server",
  "On your machine": "En tu máquina",
  Retry: "Reintentar",
  "Worth retrying": "Vale la pena reintentar",
  "Retrying won't help": "Reintentar no sirve",
  "What happened": "Qué pasó",
  "What to do": "Qué hacer",
  "Extra fields on this error": "Campos extra de este error",
  "Where this comes from": "De dónde viene",
  "The control plane sent this in an error envelope. Check `error.code` in your code, not `error.message`, because messages are translated and can change.":
    "El control plane envió esto en un error envelope. En tu código, revisa `error.code` y no `error.message`, porque los mensajes se traducen y pueden cambiar.",
  "`nport` raised this on your machine. Nothing went over the network, so there's no request to retry and no `requestId` to quote.":
    "`nport` generó esto en tu máquina. No salió nada a la red, así que no hay request que reintentar ni `requestId` que citar.",

  // Navbar, footer, chrome
  "How it works": "Cómo funciona",
  Features: "Funciones",
  "vs ngrok": "vs ngrok",
  Docs: "Documentación",
  Download: "Descargar",
  Language: "Idioma",
  "Gives localhost a public URL through Cloudflare's edge.":
    "Le da a tu localhost una URL pública a través del edge de Cloudflare.",
  "Powered by Cloudflare": "Funciona con Cloudflare",
  Product: "Producto",
  "Error codes": "Error codes",
  Project: "Proyecto",
  "Report an issue": "Reporta un problema",
  Support: "Apoya el proyecto",
  "No paid tier. Coffees cover the server bill.":
    "No hay plan de pago. Los cafés pagan los servers.",
  "Created by Nick (Ngoc Pham)": "Creado por Nick (Ngoc Pham)",
  "Made with ❤️ in Vietnam": "Hecho con ❤️ en Vietnam",

  // Hero: one sentence split over two lines
  "Put localhost online": "Pon tu localhost en internet",
  "with one command.": "con un solo comando.",
  "Pick a subdomain and your local server gets a public URL, with HTTPS set up for you. There's no signup. You can also run the backend on your own Cloudflare account instead of the shared one.":
    "Elige un subdomain y tu server local tendrá una URL pública, con HTTPS ya configurado. No hace falta registrarse. Si prefieres, puedes correr el backend en tu propia Cloudflare account en lugar del compartido.",
  "For macOS, Windows and Linux, on x64 and ARM.": "Para macOS, Windows y Linux, en x64 y ARM.",

  // Download button
  "Install with {manager}": "Instalar con {manager}",
  Copied: "Copiado",
  "Download for {os}": "Descargar para {os}",
  "Other downloads": "Otras descargas",
  "Copy command": "Copiar comando",
  "Desktop app": "App de escritorio",
  "Desktop app for {os} on {build}": "App de escritorio para {os} en {build}",
  "The CLI for {os}, installed with {manager}": "La CLI para {os}, instalada con {manager}",
  "all commands": "todos los comandos",
  "download the binary": "descargar el binary",

  // Live demo
  "A working demo of the NPort desktop app": "Una demo funcional de la app de escritorio de NPort",
  "The desktop app, running in your browser. The servers are live; the tunnels are demo data. Click around.":
    "La app de escritorio, corriendo en tu navegador. Los servidores son reales; los tunnels son de prueba. Haz clic donde quieras.",

  // How it works
  "From a local port to a public URL in three steps":
    "De un port local a una URL pública en tres pasos",
  "Getting a tunnel, in three steps": "Tu tunnel en tres pasos",
  "Pick a port": "Elige el port",
  "Open the app, click New Tunnel and enter the port your dev server is running on.":
    "Abre la app, haz clic en Nuevo tunnel y escribe el port donde corre tu dev server.",
  "Name your URL": "Ponle nombre a la URL",
  "Choose a subdomain nobody else is using, like `myapp.nport.link`. It stays yours for the session.":
    "Elige un subdomain que nadie esté usando, como `myapp.nport.link`. Es tuyo mientras dure la sesión.",
  "Share it": "Compártela",
  "Copy the link and send it to whoever needs it. It works over HTTPS as soon as the tunnel is up.":
    "Copia el link y mándalo a quien lo necesite. Funciona por HTTPS en cuanto el tunnel arranca.",
  "How a request reaches your machine": "Cómo llega un request a tu máquina",
  Internet: "Internet",
  "anyone with the link": "cualquiera con el link",
  "Cloudflare Edge": "Cloudflare Edge",
  "330+ cities": "más de 330 ciudades",
  "Cloudflare Tunnel": "Cloudflare Tunnel",
  "encrypted connection": "conexión cifrada",
  "Your machine": "Tu máquina",
  ":3000": ":3000",

  // Features
  "What NPort does": "Qué hace NPort",
  "Custom subdomains": "Subdomain propio",
  "Choose any subdomain that isn't taken. There's no paid tier for picking your own name.":
    "Elige cualquier subdomain que esté libre. Poner tu propio nombre no requiere ningún plan de pago.",
  "Bring your own backend": "Tu propio backend",
  "Deploy the backend as a Worker on your own Cloudflare account and point NPort at it. Your tunnels then don't touch the shared backend.":
    "Haz deploy del backend como un Worker en tu propia Cloudflare account y apunta NPort a él. Así tus tunnels no pasan por el backend compartido.",
  "Automatic HTTPS": "HTTPS automático",
  "Cloudflare's edge handles TLS, so every URL is HTTPS. WebSockets and Server-Sent Events work too.":
    "El edge de Cloudflare se encarga del TLS, así que todas las URLs son HTTPS. Los WebSockets y los Server-Sent Events también funcionan.",
  "Three tunnels at once": "Tres tunnels a la vez",
  "Keep up to three tunnels open at the same time, for example your app and a webhook receiver.":
    "Ten hasta tres tunnels abiertos a la vez, por ejemplo uno para tu app y otro para recibir webhooks.",
  "No signup": "Sin registro",
  "You don't create an account or copy an API key, and there's no dashboard. Abuse limits work without knowing who you are.":
    "No creas una cuenta ni copias una API key, y no hay dashboard. Los límites contra el abuso funcionan sin saber quién eres.",
  "Desktop app and CLI": "App de escritorio y CLI",
  "Both run on macOS, Windows and Linux, on x64 and ARM.":
    "Las dos funcionan en macOS, Windows y Linux, en x64 y ARM.",

  // Compare
  Comparison: "Comparación",
  "NPort vs ngrok": "NPort vs ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "NPort frente a ngrok en precio, subdomains, cuentas, tunnels simultáneos y self-hosting.",
  Feature: "Función",
  Price: "Precio",
  Free: "Gratis",
  "Limited free tier": "Plan gratuito limitado",
  Always: "Siempre",
  "Paid only": "Solo de pago",
  "Account required": "Requiere cuenta",
  No: "No",
  Yes: "Sí",
  "Concurrent tunnels": "Tunnels simultáneos",
  "3": "3",
  "3 on free": "3 en el plan gratuito",
  "Self-hostable backend": "Backend propio",
  "Paid tiers": "Planes de pago",
  None: "Ninguno",
  "Based on ngrok's published free tier. If something here is out of date, please open an issue.":
    "Según el plan gratuito que publica ngrok. Si algo está desactualizado, abre un issue.",

  // FAQ
  FAQ: "FAQ",
  "Common questions": "Preguntas frecuentes",
  "What is NPort?": "¿Qué es NPort?",
  "NPort gives a server running on your machine a public HTTPS URL. It's a free alternative to ngrok, and it runs on Cloudflare's network instead of servers of its own.":
    "NPort le da una URL HTTPS pública a un server que corre en tu máquina. Es una alternativa gratuita a ngrok y funciona sobre la red de Cloudflare, sin servers propios.",
  "Do I need an account?": "¿Necesito una cuenta?",
  "No. You install it and run it. There's no signup, API key or dashboard, and that won't change. Abuse limits work without knowing who you are.":
    "No. Lo instalas y lo usas. No hay registro, API key ni dashboard, y eso no va a cambiar. Los límites contra el abuso funcionan sin saber quién eres.",
  "How do I install it?": "¿Cómo lo instalo?",
  "Download the desktop app from the top of this page. There are builds for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the CLI, run brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux after adding NPort's apt repository. The install page in the docs also covers updating and removing it.":
    "Descarga la app de escritorio desde arriba de esta página. Hay versiones para macOS (Apple silicon o Intel), Windows (x64 o ARM64) y Linux (x64 o ARM64). Para la CLI, ejecuta brew install tuanngocptn/tap/nport en macOS, winget install Tuanngocptn.NPort en Windows y, en Linux, sudo apt install nport después de añadir el repositorio apt de NPort. La página de instalación de la documentación también explica cómo actualizarla y desinstalarla.",
  "Is HTTPS automatic?": "¿El HTTPS es automático?",
  "Yes. Cloudflare's edge handles TLS, so every tunnel is HTTPS from the start. You don't manage any certificates.":
    "Sí. El edge de Cloudflare se encarga del TLS, así que cada tunnel es HTTPS desde el principio. No tienes que gestionar certificados.",
  "Does it support WebSockets?": "¿Funcionan los WebSockets?",
  "Yes. WebSocket connections and Server-Sent Events go through the tunnel like normal HTTP requests.":
    "Sí. Las conexiones WebSocket y los Server-Sent Events pasan por el tunnel igual que los requests HTTP normales.",
  "How long does a tunnel last?": "¿Cuánto dura un tunnel?",
  "Until the time the server gave it runs out. The server sets that limit and publishes it through its API. The app and nport only show how much time is left. Keeping NPort running holds the tunnel up until then, not longer. After that, start a new one.":
    "Hasta que se acaba el tiempo que le dio el server. El server fija ese límite y lo publica en su API. La app y nport solo muestran cuánto queda. Si dejas NPort corriendo, el tunnel sigue activo hasta entonces, no más. Después, abre uno nuevo.",
  "Can I run it on my own Cloudflare account?": "¿Puedo usarlo con mi propia Cloudflare account?",
  "Yes. Deploy the backend Worker to your own account and point nport at it with --backend. Your tunnels then run on your own zone and the logs stay in your account. The shared backend isn't involved.":
    "Sí. Haz deploy del Worker del backend en tu propia Cloudflare account y apunta nport a él con --backend. Tus tunnels corren entonces en tu propia zone y los logs se quedan en tu account. El backend compartido no interviene.",

  // Closing call to action
  "Free to use, and nothing to sign up for.": "Gratis y sin registro.",
  "If you'd rather not use the shared backend, point NPort at your own Cloudflare Worker.":
    "Si prefieres no usar el backend compartido, apunta NPort a tu propio Cloudflare Worker.",
  "Star on GitHub": "Dale una estrella en GitHub",
  "NPort has no paid tier.": "NPort no tiene plan de pago.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, a coffee helps keep it free for everyone.":
    "Lo mantiene un solo desarrollador, que paga los servers de su bolsillo. Si NPort te ahorró una suscripción, un café ayuda a que siga siendo gratis para todos.",

  // SEO
  "NPort gives your local dev server a public HTTPS URL. It's a free ngrok alternative that runs on Cloudflare's edge, with custom subdomains and no account.":
    "NPort le da a tu dev server local una URL HTTPS pública. Es una alternativa gratuita a ngrok que corre en el edge de Cloudflare, con subdomain propio y sin cuenta.",
  "NPort: a free ngrok alternative for localhost tunnels":
    "NPort: alternativa gratuita a ngrok para tunnels de localhost",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cómo darle a tu localhost una URL HTTPS pública con NPort",
  "Three steps from a local port to a URL anyone can open.":
    "Tres pasos para pasar de un port local a una URL que cualquiera puede abrir.",
}

/** Error codes and CLI flags are long and many, so each language keeps them in `reference/` (ADR-0107). */
export const TRANSLATIONS: Readonly<Record<"vibe" | "vi" | "es", Table>> = {
  vibe: { ...vibe, ...VIBE_REFERENCE },
  vi: { ...vi, ...VI_REFERENCE },
  es: { ...es, ...ES_REFERENCE },
}
