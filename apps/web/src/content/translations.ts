/**
 * The site in VN Viber, plain Vietnamese and Spanish, keyed by the English sentence (`i18n.ts`).
 *
 * `vibe` is the voice NPort launched with and what a Vietnamese browser gets (ADR-0103): the same facts
 * as `vi`, said like a friend would. Commands, hostnames and flags are never translated.
 * `i18n.test.ts` fails on a missing key, an unused one, or a dropped `{placeholder}`.
 */

import { REFERENCE as ES_REFERENCE } from "./reference/es"
import { REFERENCE as VI_REFERENCE } from "./reference/vi"
import { REFERENCE as VIBE_REFERENCE } from "./reference/vibe"

type Table = Readonly<Record<string, string>>

const vibe: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Copy",
  Arguments: "Tham số",
  Options: "Tuỳ chọn",
  Flag: "Cờ",
  "What it does": "Làm gì",
  "built in": "có sẵn",
  "Getting started": "Bắt đầu quẩy",
  Install: "Cài đặt",
  Configuration: "Cấu hình",
  Troubleshooting: "Gỡ rối",
  "Run a node": "Chạy một node",
  "CLI reference": "Tham khảo CLI",
  "Every error NPort can return or raise, with what causes it and what to do about it. Clients branch on the code, never on the message.":
    "Mọi lỗi NPort có thể trả về hoặc gặp phải, vì sao bị và xử lý sao. Client rẽ nhánh theo mã lỗi, đừng bao giờ dựa vào câu thông báo.",
  "Every failure NPort can report carries one of these. Branch on the code — messages are translated and free to change.":
    "Lỗi nào NPort báo ra cũng mang một trong mấy mã này. Rẽ nhánh theo mã nha — câu thông báo được dịch và đổi lúc nào cũng được.",
  "From the server": "Từ server",
  "{count} codes. These cross the network and carry an HTTP status.":
    "{count} mã. Mấy lỗi này đi qua mạng và có HTTP status.",
  "From your machine": "Từ máy của bạn",
  "{count} codes. Raised by nport locally; they never reach the network.":
    "{count} mã. nport báo ngay trên máy; chẳng bao giờ ra tới mạng.",
  "All error codes": "Tất cả mã lỗi",
  Origin: "Nguồn",
  Server: "Server",
  "On your machine": "Trên máy bạn",
  Retry: "Thử lại",
  "Worth retrying": "Thử lại đáng đó",
  "Retrying will not help": "Thử lại cũng vậy thôi",
  "What happened": "Chuyện gì xảy ra",
  "What to do": "Làm gì bây giờ",
  "Extra detail this error carries": "Thông tin thêm lỗi này mang theo",
  "Where this comes from": "Lỗi này từ đâu ra",
  "The control plane returned this in an error envelope. Branch on `error.code`, never on `error.message` — messages are translated and free to change.":
    "Control plane trả lỗi này trong error envelope. Rẽ nhánh theo `error.code`, đừng dựa vào `error.message` — câu thông báo được dịch và đổi lúc nào cũng được.",
  "`nport` raised this locally. It never crossed the network, so there is no request to retry and no `requestId` to quote.":
    "`nport` báo lỗi này ngay trên máy. Nó chưa hề ra mạng, nên không có request nào để thử lại, cũng không có `requestId` để báo.",
  // Navbar, footer, chrome
  "How it works": "Chạy kiểu gì",
  Features: "Tính năng",
  "vs ngrok": "So với ngrok",
  Docs: "Tài liệu",
  Download: "Tải về",
  Language: "Ngôn ngữ",
  "Localhost on the public internet, running on Cloudflare's edge.":
    "Đưa localhost lên internet, chạy trên hạ tầng biên của Cloudflare.",
  "Powered by Cloudflare": "Chạy bằng Cloudflare",
  Product: "Sản phẩm",
  "Error codes": "Mã lỗi",
  Project: "Dự án",
  "Report an issue": "Báo lỗi cho tụi mình",
  Support: "Ủng hộ",
  "No paid tier. Coffees cover the server bill.": "Không có gói trả phí. Cà phê nuôi server.",
  "Created by Nick — Ngoc Pham": "Làm bởi Nick — Ngọc Phạm",
  "Made with ❤️ in Vietnam": "Làm bằng ❤️ tại Việt Nam",

  // Hero
  "Your tunnels, your Cloudflare,": "Hầm của bạn, Cloudflare của bạn,",
  "your rules.": "luật chơi của bạn.",
  "Expose localhost over Cloudflare's edge with one command — custom subdomains, automatic HTTPS, and the option to run every tunnel on infrastructure you own. No account, ever.":
    "Một lệnh là localhost lên sóng qua Cloudflare — subdomain tự chọn, HTTPS tự có, muốn thì chạy hầm trên hạ tầng của chính bạn luôn. Khỏi tài khoản, mãi mãi.",
  "For macOS, Windows and Linux — on Apple silicon, Intel and ARM.":
    "Có cho macOS, Windows và Linux — chip Apple, Intel hay ARM đều chơi được.",

  // Download button
  "Install with {manager}": "Cài bằng {manager}",
  Copied: "Copy rồi nha",
  "Download for {os}": "Tải cho {os}",
  "Other downloads": "Bản tải khác",
  "Copy command": "Copy lệnh",
  "Desktop app": "App desktop",
  "Desktop app for {os} on {build}": "App desktop cho {os}, bản {build}",
  "The command-line tool for {os}, from {manager}": "Bản dòng lệnh cho {os}, cài qua {manager}",
  "all commands": "xem hết lệnh",
  "download the binary": "tải file chạy luôn",

  // Live demo
  "The NPort desktop app, running as a demonstration": "App desktop NPort, chạy demo ngay đây",
  "The real app, running right here. Click anything.": "App thật, chạy ngay tại đây. Bấm thử đi.",

  // How it works
  "Three steps, then Cloudflare does the rest.": "Ba bước thôi, còn lại Cloudflare lo.",
  "Getting a tunnel, in three steps": "Đào hầm trong ba bước",
  "Pick a port": "Chọn cổng",
  "Open the app, press New Tunnel and type the port your dev server is already listening on.":
    "Mở app, bấm Đào hầm mới rồi gõ cổng mà dev server của bạn đang chạy.",
  "Name your URL": "Đặt tên cho link",
  "Claim any free subdomain — `myapp.nport.link` — and it stays yours for the session.":
    "Chọn subdomain nào còn trống — `myapp.nport.link` — là của bạn suốt phiên đó.",
  "Share it": "Quăng link đi",
  "Copy the link and send it. It is live on the public internet, over HTTPS, from the moment it is claimed.":
    "Copy link rồi gửi thôi. Vừa chọn xong là link lên sóng internet, có HTTPS đàng hoàng.",
  "How a request reaches your machine": "Một request chạy tới máy bạn kiểu gì",
  Internet: "Internet",
  "anyone, anywhere": "ai cũng vào được",
  "Cloudflare Edge": "Biên Cloudflare",
  "330+ cities": "hơn 330 thành phố",
  "Cloudflare Tunnel": "Hầm Cloudflare",
  "encrypted tunnel": "hầm mã hoá",
  "Your machine": "Máy của bạn",
  ":3000": ":3000",

  // Features
  "Everything a tunnel should do, and nothing you have to sign up for.":
    "Hầm cần gì có nấy, mà khỏi phải đăng ký gì hết.",
  "Custom subdomains": "Subdomain tự chọn",
  "Always yours, no paid tier gating the URL you want.":
    "Link xịn là của bạn, không có gói trả phí nào chặn cửa.",
  "Bring your own backend": "Tự mang backend tới",
  "Point NPort at your own Cloudflare Worker and the shared infrastructure drops out entirely.":
    "Trỏ NPort về Cloudflare Worker của bạn là hạ tầng chung rút lui hẳn.",
  "Automatic HTTPS": "HTTPS tự động",
  "TLS terminated at Cloudflare's edge. WebSocket and Server-Sent Events pass straight through.":
    "TLS xử lý ngay ở biên Cloudflare. WebSocket với Server-Sent Events chạy xuyên qua ngon lành.",
  "Three tunnels at once": "Ba hầm cùng lúc",
  "Run your app, your webhook receiver and a teammate preview side by side.":
    "App của bạn, chỗ nhận webhook và bản preview cho đồng đội, chạy song song luôn.",
  "No account, ever": "Khỏi tài khoản, mãi mãi",
  "No signup, no API key, no dashboard. Abuse control happens without knowing who you are.":
    "Không đăng ký, không API key, không dashboard. Chống phá vẫn chạy mà chẳng cần biết bạn là ai.",
  "Runs anywhere you do": "Bạn ở đâu, chạy ở đó",
  "A desktop app and a CLI for macOS, Windows and Linux, on Apple silicon, Intel and ARM.":
    "App desktop và CLI cho macOS, Windows, Linux, trên chip Apple, Intel lẫn ARM.",

  // Comparison
  Comparison: "So kè",
  "NPort vs ngrok": "NPort vs ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "NPort so với ngrok về giá, subdomain, tài khoản, số hầm cùng lúc và tự host.",
  Feature: "Tính năng",
  Price: "Giá",
  Free: "Free",
  "Free tier, limited": "Có gói free, bị giới hạn",
  Always: "Luôn luôn",
  "Paid only": "Phải trả tiền",
  "Account required": "Bắt buộc tài khoản",
  No: "Không",
  Yes: "Có",
  "Concurrent tunnels": "Số hầm cùng lúc",
  "3": "3",
  "3 on free": "3 với gói free",
  "Self-hostable backend": "Tự host backend",
  "Free forever": "Free trọn đời",
  "Paid tiers": "Có gói trả phí",
  "Compared against ngrok's published free tier. If something here is out of date, please open an issue — a comparison that has gone stale is worse than none.":
    "So với gói free ngrok đang công bố. Thấy chỗ nào cũ rồi thì báo tụi mình nha — so sánh sai còn tệ hơn không so.",

  // Closing CTA
  "Free forever. No account. One command.": "Free trọn đời. Khỏi tài khoản. Một lệnh là xong.",
  "Point NPort at your own Cloudflare Worker and every tunnel runs on infrastructure you control.":
    "Trỏ NPort về Cloudflare Worker của bạn là mọi hầm chạy trên hạ tầng bạn nắm.",
  "Star on GitHub": "Thả sao trên GitHub",
  "NPort has no paid tier. It runs on coffee.": "NPort không có gói trả phí. Nó chạy bằng cà phê.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, sending a few back keeps it free for everyone else.":
    "Có một ông dev ôm hết, tự móc túi trả tiền server. Nếu NPort giúp bạn bớt một khoản đăng ký, gửi lại vài ly cà phê là giữ nó free cho cả làng.",

  // FAQ
  Questions: "Hỏi nhanh",
  "Questions people actually ask.": "Mấy câu mọi người hay hỏi thiệt.",
  "What is NPort?": "NPort là gì?",
  "NPort gives your local development server a public HTTPS URL. It is a free alternative to ngrok, and it runs over Cloudflare's edge network rather than servers of its own.":
    "NPort cho dev server trên máy bạn một link HTTPS công khai. Nó là hàng thay ngrok miễn phí, chạy trên mạng biên của Cloudflare chứ không cần server riêng.",
  "Do I need an account?": "Có cần tài khoản không?",
  "No. There is no signup, no API key and no dashboard, and there never will be — abuse control works without knowing who you are. Install it and run it.":
    "Không. Không đăng ký, không API key, không dashboard, và sẽ không bao giờ có — chống phá vẫn chạy mà không cần biết bạn là ai. Cài xong là quẩy.",
  "How do I install it?": "Cài kiểu gì?",
  "Download the desktop app from the top of this page, for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the command line, install the CLI with brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux once NPort's apt repository is added. The install page in the docs has every command, including updating and removing it.":
    "Tải app desktop ở đầu trang này, có cho macOS (chip Apple hoặc Intel), Windows (x64 hoặc ARM64), Linux (x64 hoặc ARM64). Mê dòng lệnh thì cài CLI bằng brew install tuanngocptn/tap/nport trên macOS, winget install Tuanngocptn.NPort trên Windows, sudo apt install nport trên Linux sau khi thêm kho apt của NPort. Trang cài đặt trong tài liệu có đủ hết lệnh, kể cả cập nhật với gỡ.",
  "Is HTTPS automatic?": "HTTPS có tự có không?",
  "Yes. TLS is terminated at Cloudflare's edge, so every tunnel is HTTPS from the moment it is claimed and there are no certificates to manage.":
    "Có. TLS xử lý ở biên Cloudflare nên hầm nào vừa tạo là có HTTPS liền, khỏi lo chứng chỉ.",
  "Does it support WebSockets?": "Có chạy WebSocket không?",
  "Yes. WebSocket connections and Server-Sent Events pass through the tunnel alongside ordinary HTTP requests.":
    "Có. WebSocket với Server-Sent Events chạy qua hầm chung với request HTTP bình thường.",
  "How long does a tunnel last?": "Một hầm sống được bao lâu?",
  "Until the lifetime the server gave it runs out. The server owns that limit and publishes it through its API; the app and nport show the time left rather than deciding it. Keeping the client running holds the tunnel up until then, not past it — after that, start a new one.":
    "Tới khi hết thời gian server cấp cho nó. Server mới là người quyết và công bố giới hạn đó qua API; app với nport chỉ hiện thời gian còn lại thôi. Để client chạy là hầm sống tới lúc đó, không lâu hơn — hết thì đào hầm mới.",
  "Can I run it on my own Cloudflare account?":
    "Chạy trên tài khoản Cloudflare của tui được không?",
  "Yes. Deploy the backend Worker into your own account, point nport at it with --backend, and the shared infrastructure drops out entirely: your tunnels, your zone, your logs.":
    "Được. Deploy Worker backend vào tài khoản của bạn, trỏ nport về nó bằng --backend, vậy là hạ tầng chung rút lui hẳn: hầm của bạn, zone của bạn, log của bạn.",

  // Metadata and structured data
  "NPort — free ngrok alternative for tunnelling localhost":
    "NPort — hàng thay ngrok miễn phí để đưa localhost lên mạng",
  "Give your local development server a public HTTPS URL. NPort is a free ngrok alternative with custom subdomains and no account, running on Cloudflare's edge.":
    "Cho dev server trên máy bạn một link HTTPS công khai. NPort là hàng thay ngrok miễn phí, subdomain tự chọn, khỏi tài khoản, chạy trên biên của Cloudflare.",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cách cho localhost một link HTTPS công khai bằng NPort",
  "Three steps from a local port to a URL anyone can open.":
    "Ba bước từ một cổng trên máy tới link ai cũng mở được.",
}

const vi: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Sao chép",
  Arguments: "Đối số",
  Options: "Tùy chọn",
  Flag: "Cờ",
  "What it does": "Chức năng",
  "built in": "tích hợp sẵn",
  "Getting started": "Bắt đầu",
  Install: "Cài đặt",
  Configuration: "Cấu hình",
  Troubleshooting: "Khắc phục sự cố",
  "Run a node": "Vận hành một node",
  "CLI reference": "Tài liệu tham khảo CLI",
  "Every error NPort can return or raise, with what causes it and what to do about it. Clients branch on the code, never on the message.":
    "Mọi lỗi NPort có thể trả về hoặc phát sinh, cùng nguyên nhân và cách xử lý. Client phân nhánh theo mã lỗi, không bao giờ theo nội dung thông báo.",
  "Every failure NPort can report carries one of these. Branch on the code — messages are translated and free to change.":
    "Mọi lỗi NPort báo cáo đều mang một trong các mã này. Hãy phân nhánh theo mã — nội dung thông báo được dịch và có thể thay đổi.",
  "From the server": "Từ máy chủ",
  "{count} codes. These cross the network and carry an HTTP status.":
    "{count} mã. Các lỗi này đi qua mạng và kèm mã trạng thái HTTP.",
  "From your machine": "Từ máy của bạn",
  "{count} codes. Raised by nport locally; they never reach the network.":
    "{count} mã. Do nport phát sinh cục bộ; không bao giờ đi qua mạng.",
  "All error codes": "Tất cả mã lỗi",
  Origin: "Nguồn gốc",
  Server: "Máy chủ",
  "On your machine": "Trên máy của bạn",
  Retry: "Thử lại",
  "Worth retrying": "Nên thử lại",
  "Retrying will not help": "Thử lại không giúp được",
  "What happened": "Điều gì đã xảy ra",
  "What to do": "Cách xử lý",
  "Extra detail this error carries": "Thông tin bổ sung đi kèm lỗi này",
  "Where this comes from": "Nguồn gốc của lỗi",
  "The control plane returned this in an error envelope. Branch on `error.code`, never on `error.message` — messages are translated and free to change.":
    "Control plane trả về lỗi này trong một error envelope. Hãy phân nhánh theo `error.code`, không bao giờ theo `error.message` — nội dung thông báo được dịch và có thể thay đổi.",
  "`nport` raised this locally. It never crossed the network, so there is no request to retry and no `requestId` to quote.":
    "`nport` phát sinh lỗi này cục bộ. Lỗi chưa từng đi qua mạng, nên không có yêu cầu nào để thử lại và không có `requestId` để trích dẫn.",
  // Navbar, footer, chrome
  "How it works": "Cách hoạt động",
  Features: "Tính năng",
  "vs ngrok": "So với ngrok",
  Docs: "Tài liệu",
  Download: "Tải về",
  Language: "Ngôn ngữ",
  "Localhost on the public internet, running on Cloudflare's edge.":
    "Đưa localhost ra internet công khai, chạy trên mạng biên của Cloudflare.",
  "Powered by Cloudflare": "Vận hành trên Cloudflare",
  Product: "Sản phẩm",
  "Error codes": "Mã lỗi",
  Project: "Dự án",
  "Report an issue": "Báo lỗi",
  Support: "Ủng hộ",
  "No paid tier. Coffees cover the server bill.":
    "Không có gói trả phí. Tiền cà phê trang trải chi phí máy chủ.",
  "Created by Nick — Ngoc Pham": "Tác giả: Nick — Phạm Ngọc",
  "Made with ❤️ in Vietnam": "Làm với ❤️ tại Việt Nam",

  // Hero
  "Your tunnels, your Cloudflare,": "Đường hầm của bạn, Cloudflare của bạn,",
  "your rules.": "quy tắc của bạn.",
  "Expose localhost over Cloudflare's edge with one command — custom subdomains, automatic HTTPS, and the option to run every tunnel on infrastructure you own. No account, ever.":
    "Đưa localhost ra internet qua mạng biên Cloudflare chỉ với một lệnh — tên miền con tùy chọn, HTTPS tự động, và có thể chạy mọi đường hầm trên hạ tầng của chính bạn. Không bao giờ cần tài khoản.",
  "For macOS, Windows and Linux — on Apple silicon, Intel and ARM.":
    "Dành cho macOS, Windows và Linux — trên chip Apple, Intel và ARM.",

  // Download button
  "Install with {manager}": "Cài bằng {manager}",
  Copied: "Đã sao chép",
  "Download for {os}": "Tải cho {os}",
  "Other downloads": "Bản tải khác",
  "Copy command": "Sao chép lệnh",
  "Desktop app": "Ứng dụng desktop",
  "Desktop app for {os} on {build}": "Ứng dụng desktop cho {os}, bản {build}",
  "The command-line tool for {os}, from {manager}": "Công cụ dòng lệnh cho {os}, qua {manager}",
  "all commands": "tất cả lệnh",
  "download the binary": "tải tệp thực thi",

  // Live demo
  "The NPort desktop app, running as a demonstration": "Ứng dụng desktop NPort, chạy trình diễn",
  "The real app, running right here. Click anything.":
    "Ứng dụng thật, đang chạy ngay tại đây. Hãy bấm thử.",

  // How it works
  "Three steps, then Cloudflare does the rest.": "Ba bước, phần còn lại do Cloudflare đảm nhận.",
  "Getting a tunnel, in three steps": "Tạo đường hầm trong ba bước",
  "Pick a port": "Chọn cổng",
  "Open the app, press New Tunnel and type the port your dev server is already listening on.":
    "Mở ứng dụng, bấm Tunnel mới và nhập cổng mà máy chủ phát triển của bạn đang lắng nghe.",
  "Name your URL": "Đặt tên địa chỉ",
  "Claim any free subdomain — `myapp.nport.link` — and it stays yours for the session.":
    "Chọn một tên miền con còn trống — `myapp.nport.link` — và nó thuộc về bạn trong suốt phiên.",
  "Share it": "Chia sẻ",
  "Copy the link and send it. It is live on the public internet, over HTTPS, from the moment it is claimed.":
    "Sao chép liên kết và gửi đi. Liên kết hoạt động trên internet công khai, qua HTTPS, ngay khi được tạo.",
  "How a request reaches your machine": "Một yêu cầu đến máy của bạn như thế nào",
  Internet: "Internet",
  "anyone, anywhere": "bất kỳ ai, ở đâu",
  "Cloudflare Edge": "Mạng biên Cloudflare",
  "330+ cities": "hơn 330 thành phố",
  "Cloudflare Tunnel": "Cloudflare Tunnel",
  "encrypted tunnel": "đường hầm mã hóa",
  "Your machine": "Máy của bạn",
  ":3000": ":3000",

  // Features
  "Everything a tunnel should do, and nothing you have to sign up for.":
    "Mọi điều một đường hầm cần làm, và không cần đăng ký gì cả.",
  "Custom subdomains": "Tên miền con tùy chọn",
  "Always yours, no paid tier gating the URL you want.":
    "Luôn thuộc về bạn, không có gói trả phí nào giới hạn địa chỉ bạn muốn.",
  "Bring your own backend": "Dùng backend của riêng bạn",
  "Point NPort at your own Cloudflare Worker and the shared infrastructure drops out entirely.":
    "Trỏ NPort tới Cloudflare Worker của bạn và hạ tầng dùng chung hoàn toàn đứng ngoài.",
  "Automatic HTTPS": "HTTPS tự động",
  "TLS terminated at Cloudflare's edge. WebSocket and Server-Sent Events pass straight through.":
    "TLS được xử lý tại mạng biên Cloudflare. WebSocket và Server-Sent Events đi thẳng qua.",
  "Three tunnels at once": "Ba đường hầm cùng lúc",
  "Run your app, your webhook receiver and a teammate preview side by side.":
    "Chạy song song ứng dụng, bộ nhận webhook và bản xem trước cho đồng nghiệp.",
  "No account, ever": "Không bao giờ cần tài khoản",
  "No signup, no API key, no dashboard. Abuse control happens without knowing who you are.":
    "Không đăng ký, không API key, không bảng điều khiển. Việc chống lạm dụng diễn ra mà không cần biết bạn là ai.",
  "Runs anywhere you do": "Chạy ở mọi nơi bạn làm việc",
  "A desktop app and a CLI for macOS, Windows and Linux, on Apple silicon, Intel and ARM.":
    "Ứng dụng desktop và CLI cho macOS, Windows và Linux, trên chip Apple, Intel và ARM.",

  // Comparison
  Comparison: "So sánh",
  "NPort vs ngrok": "NPort và ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "So sánh NPort với ngrok về giá, tên miền con, tài khoản, số đường hầm đồng thời và khả năng tự triển khai.",
  Feature: "Tính năng",
  Price: "Giá",
  Free: "Miễn phí",
  "Free tier, limited": "Gói miễn phí, có giới hạn",
  Always: "Luôn có",
  "Paid only": "Chỉ gói trả phí",
  "Account required": "Yêu cầu tài khoản",
  No: "Không",
  Yes: "Có",
  "Concurrent tunnels": "Đường hầm đồng thời",
  "3": "3",
  "3 on free": "3 với gói miễn phí",
  "Self-hostable backend": "Tự triển khai backend",
  "Free forever": "Miễn phí vĩnh viễn",
  "Paid tiers": "Có gói trả phí",
  "Compared against ngrok's published free tier. If something here is out of date, please open an issue — a comparison that has gone stale is worse than none.":
    "So sánh với gói miễn phí ngrok công bố. Nếu thông tin nào đã cũ, vui lòng báo lỗi — một bảng so sánh lỗi thời còn tệ hơn không có.",

  // Closing CTA
  "Free forever. No account. One command.": "Miễn phí vĩnh viễn. Không tài khoản. Một lệnh.",
  "Point NPort at your own Cloudflare Worker and every tunnel runs on infrastructure you control.":
    "Trỏ NPort tới Cloudflare Worker của bạn và mọi đường hầm chạy trên hạ tầng do bạn kiểm soát.",
  "Star on GitHub": "Gắn sao trên GitHub",
  "NPort has no paid tier. It runs on coffee.": "NPort không có gói trả phí. Nó chạy nhờ cà phê.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, sending a few back keeps it free for everyone else.":
    "Một lập trình viên duy trì dự án và tự trả chi phí máy chủ. Nếu NPort giúp bạn bỏ được một gói đăng ký, gửi lại một ít sẽ giúp nó miễn phí cho mọi người.",

  // FAQ
  Questions: "Câu hỏi",
  "Questions people actually ask.": "Những câu hỏi thường gặp.",
  "What is NPort?": "NPort là gì?",
  "NPort gives your local development server a public HTTPS URL. It is a free alternative to ngrok, and it runs over Cloudflare's edge network rather than servers of its own.":
    "NPort cấp cho máy chủ phát triển trên máy bạn một địa chỉ HTTPS công khai. Đây là giải pháp thay thế ngrok miễn phí, chạy trên mạng biên của Cloudflare thay vì máy chủ riêng.",
  "Do I need an account?": "Tôi có cần tài khoản không?",
  "No. There is no signup, no API key and no dashboard, and there never will be — abuse control works without knowing who you are. Install it and run it.":
    "Không. Không đăng ký, không API key, không bảng điều khiển, và sẽ không bao giờ có — việc chống lạm dụng hoạt động mà không cần biết bạn là ai. Chỉ cần cài đặt và chạy.",
  "How do I install it?": "Cài đặt như thế nào?",
  "Download the desktop app from the top of this page, for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the command line, install the CLI with brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux once NPort's apt repository is added. The install page in the docs has every command, including updating and removing it.":
    "Tải ứng dụng desktop ở đầu trang này, dành cho macOS (chip Apple hoặc Intel), Windows (x64 hoặc ARM64), Linux (x64 hoặc ARM64). Với dòng lệnh, cài CLI bằng brew install tuanngocptn/tap/nport trên macOS, winget install Tuanngocptn.NPort trên Windows, sudo apt install nport trên Linux sau khi thêm kho apt của NPort. Trang cài đặt trong tài liệu có đầy đủ các lệnh, kể cả cập nhật và gỡ bỏ.",
  "Is HTTPS automatic?": "HTTPS có tự động không?",
  "Yes. TLS is terminated at Cloudflare's edge, so every tunnel is HTTPS from the moment it is claimed and there are no certificates to manage.":
    "Có. TLS được xử lý tại mạng biên Cloudflare, nên mọi đường hầm đều dùng HTTPS ngay khi được tạo và bạn không phải quản lý chứng chỉ.",
  "Does it support WebSockets?": "Có hỗ trợ WebSocket không?",
  "Yes. WebSocket connections and Server-Sent Events pass through the tunnel alongside ordinary HTTP requests.":
    "Có. Kết nối WebSocket và Server-Sent Events đi qua đường hầm cùng với các yêu cầu HTTP thông thường.",
  "How long does a tunnel last?": "Một đường hầm tồn tại bao lâu?",
  "Until the lifetime the server gave it runs out. The server owns that limit and publishes it through its API; the app and nport show the time left rather than deciding it. Keeping the client running holds the tunnel up until then, not past it — after that, start a new one.":
    "Cho đến khi hết thời hạn máy chủ cấp. Máy chủ quyết định giới hạn đó và công bố qua API; ứng dụng và nport chỉ hiển thị thời gian còn lại. Giữ client chạy thì đường hầm hoạt động đến lúc đó, không lâu hơn — sau đó hãy tạo đường hầm mới.",
  "Can I run it on my own Cloudflare account?":
    "Tôi có thể chạy trên tài khoản Cloudflare của mình không?",
  "Yes. Deploy the backend Worker into your own account, point nport at it with --backend, and the shared infrastructure drops out entirely: your tunnels, your zone, your logs.":
    "Có. Triển khai Worker backend vào tài khoản của bạn, trỏ nport tới nó bằng --backend, và hạ tầng dùng chung hoàn toàn đứng ngoài: đường hầm, zone và nhật ký đều là của bạn.",

  // Metadata and structured data
  "NPort — free ngrok alternative for tunnelling localhost":
    "NPort — giải pháp thay thế ngrok miễn phí để đưa localhost ra internet",
  "Give your local development server a public HTTPS URL. NPort is a free ngrok alternative with custom subdomains and no account, running on Cloudflare's edge.":
    "Cấp cho máy chủ phát triển trên máy bạn một địa chỉ HTTPS công khai. NPort là giải pháp thay thế ngrok miễn phí, có tên miền con tùy chọn, không cần tài khoản, chạy trên mạng biên Cloudflare.",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cách cấp cho localhost một địa chỉ HTTPS công khai bằng NPort",
  "Three steps from a local port to a URL anyone can open.":
    "Ba bước từ một cổng trên máy đến địa chỉ ai cũng mở được.",
}

const es: Table = {
  // Docs, error pages and the CLI reference
  Copy: "Copiar",
  Arguments: "Argumentos",
  Options: "Opciones",
  Flag: "Opción",
  "What it does": "Qué hace",
  "built in": "incorporada",
  "Getting started": "Primeros pasos",
  Install: "Instalación",
  Configuration: "Configuración",
  Troubleshooting: "Solución de problemas",
  "Run a node": "Ejecuta un nodo",
  "CLI reference": "Referencia de la CLI",
  "Every error NPort can return or raise, with what causes it and what to do about it. Clients branch on the code, never on the message.":
    "Todos los errores que NPort puede devolver o generar, con su causa y qué hacer. Los clientes deciden según el código, nunca según el mensaje.",
  "Every failure NPort can report carries one of these. Branch on the code — messages are translated and free to change.":
    "Cada fallo que NPort puede informar lleva uno de estos códigos. Decide según el código: los mensajes se traducen y pueden cambiar.",
  "From the server": "Del servidor",
  "{count} codes. These cross the network and carry an HTTP status.":
    "{count} códigos. Viajan por la red y llevan un estado HTTP.",
  "From your machine": "De tu máquina",
  "{count} codes. Raised by nport locally; they never reach the network.":
    "{count} códigos. Los genera nport en local; nunca llegan a la red.",
  "All error codes": "Todos los códigos de error",
  Origin: "Origen",
  Server: "Servidor",
  "On your machine": "En tu máquina",
  Retry: "Reintentar",
  "Worth retrying": "Vale la pena reintentar",
  "Retrying will not help": "Reintentar no servirá",
  "What happened": "Qué pasó",
  "What to do": "Qué hacer",
  "Extra detail this error carries": "Detalle adicional que lleva este error",
  "Where this comes from": "De dónde viene",
  "The control plane returned this in an error envelope. Branch on `error.code`, never on `error.message` — messages are translated and free to change.":
    "El plano de control lo devolvió en un sobre de error. Decide según `error.code`, nunca según `error.message`: los mensajes se traducen y pueden cambiar.",
  "`nport` raised this locally. It never crossed the network, so there is no request to retry and no `requestId` to quote.":
    "`nport` lo generó en local. Nunca pasó por la red, así que no hay petición que reintentar ni `requestId` que citar.",
  // Navbar, footer, chrome
  "How it works": "Cómo funciona",
  Features: "Funciones",
  "vs ngrok": "vs ngrok",
  Docs: "Documentación",
  Download: "Descargar",
  Language: "Idioma",
  "Localhost on the public internet, running on Cloudflare's edge.":
    "Tu localhost en internet, sobre la red perimetral de Cloudflare.",
  "Powered by Cloudflare": "Funciona sobre Cloudflare",
  Product: "Producto",
  "Error codes": "Códigos de error",
  Project: "Proyecto",
  "Report an issue": "Reportar un problema",
  Support: "Apoyo",
  "No paid tier. Coffees cover the server bill.":
    "Sin plan de pago. Los cafés pagan los servidores.",
  "Created by Nick — Ngoc Pham": "Creado por Nick — Ngoc Pham",
  "Made with ❤️ in Vietnam": "Hecho con ❤️ en Vietnam",

  // Hero
  "Your tunnels, your Cloudflare,": "Tus túneles, tu Cloudflare,",
  "your rules.": "tus reglas.",
  "Expose localhost over Cloudflare's edge with one command — custom subdomains, automatic HTTPS, and the option to run every tunnel on infrastructure you own. No account, ever.":
    "Expón tu localhost en la red de Cloudflare con un solo comando: subdominios a tu medida, HTTPS automático y la opción de correr cada túnel en tu propia infraestructura. Sin cuenta, nunca.",
  "For macOS, Windows and Linux — on Apple silicon, Intel and ARM.":
    "Para macOS, Windows y Linux, en Apple silicon, Intel y ARM.",

  // Download button
  "Install with {manager}": "Instalar con {manager}",
  Copied: "Copiado",
  "Download for {os}": "Descargar para {os}",
  "Other downloads": "Otras descargas",
  "Copy command": "Copiar comando",
  "Desktop app": "App de escritorio",
  "Desktop app for {os} on {build}": "App de escritorio para {os} en {build}",
  "The command-line tool for {os}, from {manager}":
    "La herramienta de línea de comandos para {os}, vía {manager}",
  "all commands": "todos los comandos",
  "download the binary": "descargar el binario",

  // Live demo
  "The NPort desktop app, running as a demonstration":
    "La app de escritorio de NPort, en modo demostración",
  "The real app, running right here. Click anything.":
    "La app real, funcionando aquí mismo. Haz clic donde quieras.",

  // How it works
  "Three steps, then Cloudflare does the rest.": "Tres pasos y Cloudflare hace el resto.",
  "Getting a tunnel, in three steps": "Un túnel en tres pasos",
  "Pick a port": "Elige un puerto",
  "Open the app, press New Tunnel and type the port your dev server is already listening on.":
    "Abre la app, pulsa Nuevo túnel y escribe el puerto en el que ya escucha tu servidor de desarrollo.",
  "Name your URL": "Ponle nombre a tu URL",
  "Claim any free subdomain — `myapp.nport.link` — and it stays yours for the session.":
    "Reclama cualquier subdominio libre, como `myapp.nport.link`, y es tuyo durante la sesión.",
  "Share it": "Compártelo",
  "Copy the link and send it. It is live on the public internet, over HTTPS, from the moment it is claimed.":
    "Copia el enlace y envíalo. Está en internet, con HTTPS, desde el momento en que lo reclamas.",
  "How a request reaches your machine": "Cómo llega una petición a tu máquina",
  Internet: "Internet",
  "anyone, anywhere": "cualquiera, desde donde sea",
  "Cloudflare Edge": "Red de Cloudflare",
  "330+ cities": "más de 330 ciudades",
  "Cloudflare Tunnel": "Cloudflare Tunnel",
  "encrypted tunnel": "túnel cifrado",
  "Your machine": "Tu máquina",
  ":3000": ":3000",

  // Features
  "Everything a tunnel should do, and nothing you have to sign up for.":
    "Todo lo que un túnel debe hacer, sin registrarte en nada.",
  "Custom subdomains": "Subdominios a tu medida",
  "Always yours, no paid tier gating the URL you want.":
    "Siempre tuyos, sin un plan de pago que bloquee la URL que quieres.",
  "Bring your own backend": "Usa tu propio backend",
  "Point NPort at your own Cloudflare Worker and the shared infrastructure drops out entirely.":
    "Apunta NPort a tu propio Cloudflare Worker y la infraestructura compartida queda fuera por completo.",
  "Automatic HTTPS": "HTTPS automático",
  "TLS terminated at Cloudflare's edge. WebSocket and Server-Sent Events pass straight through.":
    "TLS terminado en la red de Cloudflare. WebSocket y Server-Sent Events pasan directamente.",
  "Three tunnels at once": "Tres túneles a la vez",
  "Run your app, your webhook receiver and a teammate preview side by side.":
    "Tu app, tu receptor de webhooks y una vista previa para tu equipo, en paralelo.",
  "No account, ever": "Sin cuenta, nunca",
  "No signup, no API key, no dashboard. Abuse control happens without knowing who you are.":
    "Sin registro, sin API key, sin panel. El control de abusos funciona sin saber quién eres.",
  "Runs anywhere you do": "Funciona donde tú trabajes",
  "A desktop app and a CLI for macOS, Windows and Linux, on Apple silicon, Intel and ARM.":
    "Una app de escritorio y una CLI para macOS, Windows y Linux, en Apple silicon, Intel y ARM.",

  // Comparison
  Comparison: "Comparación",
  "NPort vs ngrok": "NPort vs ngrok",
  "How NPort compares to ngrok on price, subdomains, accounts, concurrency and self-hosting.":
    "Cómo se compara NPort con ngrok en precio, subdominios, cuentas, túneles simultáneos y autoalojamiento.",
  Feature: "Función",
  Price: "Precio",
  Free: "Gratis",
  "Free tier, limited": "Plan gratuito, limitado",
  Always: "Siempre",
  "Paid only": "Solo de pago",
  "Account required": "Cuenta obligatoria",
  No: "No",
  Yes: "Sí",
  "Concurrent tunnels": "Túneles simultáneos",
  "3": "3",
  "3 on free": "3 en el plan gratuito",
  "Self-hostable backend": "Backend autoalojable",
  "Free forever": "Gratis para siempre",
  "Paid tiers": "Planes de pago",
  "Compared against ngrok's published free tier. If something here is out of date, please open an issue — a comparison that has gone stale is worse than none.":
    "Comparado con el plan gratuito publicado por ngrok. Si algo está desactualizado, abre un issue: una comparación obsoleta es peor que ninguna.",

  // Closing CTA
  "Free forever. No account. One command.": "Gratis para siempre. Sin cuenta. Un comando.",
  "Point NPort at your own Cloudflare Worker and every tunnel runs on infrastructure you control.":
    "Apunta NPort a tu propio Cloudflare Worker y cada túnel corre en infraestructura que tú controlas.",
  "Star on GitHub": "Dale una estrella en GitHub",
  "NPort has no paid tier. It runs on coffee.": "NPort no tiene plan de pago. Funciona con café.",
  "One developer maintains it and pays the server bills out of pocket. If NPort replaced a subscription for you, sending a few back keeps it free for everyone else.":
    "Lo mantiene un solo desarrollador que paga los servidores de su bolsillo. Si NPort te ahorró una suscripción, devolver un poco lo mantiene gratis para todos.",

  // FAQ
  Questions: "Preguntas",
  "Questions people actually ask.": "Lo que la gente pregunta de verdad.",
  "What is NPort?": "¿Qué es NPort?",
  "NPort gives your local development server a public HTTPS URL. It is a free alternative to ngrok, and it runs over Cloudflare's edge network rather than servers of its own.":
    "NPort le da a tu servidor de desarrollo local una URL HTTPS pública. Es una alternativa gratuita a ngrok y funciona sobre la red perimetral de Cloudflare, no sobre servidores propios.",
  "Do I need an account?": "¿Necesito una cuenta?",
  "No. There is no signup, no API key and no dashboard, and there never will be — abuse control works without knowing who you are. Install it and run it.":
    "No. No hay registro, ni API key, ni panel, y nunca los habrá: el control de abusos funciona sin saber quién eres. Instálalo y úsalo.",
  "How do I install it?": "¿Cómo lo instalo?",
  "Download the desktop app from the top of this page, for macOS (Apple silicon or Intel), Windows (x64 or ARM64), Linux (x64 or ARM64). For the command line, install the CLI with brew install tuanngocptn/tap/nport on macOS, winget install Tuanngocptn.NPort on Windows, sudo apt install nport on Linux once NPort's apt repository is added. The install page in the docs has every command, including updating and removing it.":
    "Descarga la app de escritorio desde lo alto de esta página, para macOS (Apple silicon o Intel), Windows (x64 o ARM64) y Linux (x64 o ARM64). Para la línea de comandos, instala la CLI con brew install tuanngocptn/tap/nport en macOS, winget install Tuanngocptn.NPort en Windows, y sudo apt install nport en Linux después de añadir el repositorio apt de NPort. La página de instalación de la documentación tiene todos los comandos, incluidos los de actualizar y desinstalar.",
  "Is HTTPS automatic?": "¿El HTTPS es automático?",
  "Yes. TLS is terminated at Cloudflare's edge, so every tunnel is HTTPS from the moment it is claimed and there are no certificates to manage.":
    "Sí. TLS se termina en la red de Cloudflare, así que cada túnel usa HTTPS desde que lo reclamas y no hay certificados que gestionar.",
  "Does it support WebSockets?": "¿Soporta WebSockets?",
  "Yes. WebSocket connections and Server-Sent Events pass through the tunnel alongside ordinary HTTP requests.":
    "Sí. Las conexiones WebSocket y los Server-Sent Events pasan por el túnel junto con las peticiones HTTP normales.",
  "How long does a tunnel last?": "¿Cuánto dura un túnel?",
  "Until the lifetime the server gave it runs out. The server owns that limit and publishes it through its API; the app and nport show the time left rather than deciding it. Keeping the client running holds the tunnel up until then, not past it — after that, start a new one.":
    "Hasta que se agota el tiempo que le dio el servidor. El servidor decide ese límite y lo publica en su API; la app y nport muestran el tiempo restante, no lo deciden. Mantener el cliente abierto sostiene el túnel hasta entonces, no más: después, abre uno nuevo.",
  "Can I run it on my own Cloudflare account?": "¿Puedo usarlo en mi propia cuenta de Cloudflare?",
  "Yes. Deploy the backend Worker into your own account, point nport at it with --backend, and the shared infrastructure drops out entirely: your tunnels, your zone, your logs.":
    "Sí. Despliega el Worker del backend en tu cuenta, apunta nport a él con --backend y la infraestructura compartida queda fuera por completo: tus túneles, tu zona, tus registros.",

  // Metadata and structured data
  "NPort — free ngrok alternative for tunnelling localhost":
    "NPort — alternativa gratuita a ngrok para exponer localhost",
  "Give your local development server a public HTTPS URL. NPort is a free ngrok alternative with custom subdomains and no account, running on Cloudflare's edge.":
    "Dale a tu servidor de desarrollo local una URL HTTPS pública. NPort es una alternativa gratuita a ngrok con subdominios a tu medida y sin cuenta, sobre la red de Cloudflare.",
  "How to give your localhost a public HTTPS URL with NPort":
    "Cómo darle a tu localhost una URL HTTPS pública con NPort",
  "Three steps from a local port to a URL anyone can open.":
    "Tres pasos de un puerto local a una URL que cualquiera puede abrir.",
}

/** Error codes and CLI flags are long and many, so each language keeps them in `reference/` (ADR-0104). */
export const TRANSLATIONS: Readonly<Record<"vibe" | "vi" | "es", Table>> = {
  vibe: { ...vibe, ...VIBE_REFERENCE },
  vi: { ...vi, ...VI_REFERENCE },
  es: { ...es, ...ES_REFERENCE },
}
