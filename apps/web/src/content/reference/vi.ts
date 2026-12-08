/** Error-code pages and the CLI reference in plain Vietnamese, keyed by the English sentence (ADR-0107). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "Request body không hợp lệ.",
  "The body is not valid JSON, or does not match the schema":
    "Body không phải JSON hợp lệ, hoặc không khớp với schema",
  "Upgrade the client. If an official build sends this, it is a bug":
    "Hãy cập nhật client. Nếu bản build chính thức gửi request như vậy thì đó là bug",
  "That subdomain is not allowed.": "Subdomain này không được phép.",
  "The name breaks one of the subdomain rules": "Tên này vi phạm một quy tắc đặt subdomain",
  "Use 3–63 characters from `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule the name broke":
    "Dùng 3–63 ký tự trong `a-z`, `0-9` và `-`, bắt đầu và kết thúc bằng chữ cái hoặc chữ số. `details.reason` cho biết tên vi phạm quy tắc nào",
  "The proof-of-work solution is not valid.": "Lời giải proof-of-work không hợp lệ.",
  "The nonce does not solve the challenge, or the challenge's HMAC does not match":
    "Nonce không giải được challenge, hoặc HMAC của challenge không khớp",
  "Fetch a new challenge and solve it again. If this keeps happening, the client has a bug":
    "Lấy challenge mới rồi giải lại. Nếu lỗi này cứ lặp lại thì client đang có bug",
  "The proof-of-work challenge has expired.": "Challenge proof-of-work đã hết hạn.",
  "The challenge's validity window has passed": "Challenge đã quá thời gian hiệu lực",
  "Fetch a new challenge": "Lấy challenge mới",
  "That subdomain is reserved.": "Subdomain này đã được giữ trước.",
  "The name is on the reserved list": "Tên này nằm trong danh sách giữ trước",
  "Choose another name": "Chọn tên khác",
  "That owner token does not match this tunnel.": "Owner token này không khớp với tunnel.",
  "The request had no owner token for this tunnel, or had the wrong one":
    "Request không có owner token của tunnel này, hoặc gửi sai token",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Chỉ client đã tạo tunnel mới sửa hoặc đóng được nó. Hãy dùng client đó, hoặc chờ tunnel hết hạn",
  "The server list refused to add your server.": "Danh sách server từ chối thêm server của bạn.",
  "Your server's domain proof is missing or wrong, or the server list could not reach your server's `/v1/meta`":
    "Server của bạn thiếu hoặc sai bằng chứng sở hữu domain, hoặc danh sách server không gọi được `/v1/meta` của server bạn",
  "Publish the `_nport-node` TXT record that proves you control your server's domain. `docs/SELF_HOSTING.md` in the NPort repository shows how. `details.reason` says which check failed":
    "Tạo TXT record `_nport-node` để chứng minh bạn quản lý domain của server. Cách làm có trong `docs/SELF_HOSTING.md` ở repo NPort. `details.reason` cho biết bước kiểm tra nào không qua",
  "No tunnel exists for that subdomain.": "Không có tunnel nào dùng subdomain này.",
  "No tunnel with that name exists": "Không có tunnel nào mang tên này",
  "Nothing to do. It may have expired already":
    "Bạn không cần làm gì. Có thể tunnel đã hết hạn rồi",
  "That subdomain is in use.": "Subdomain này đang được dùng.",
  "Someone else has a tunnel on that name right now": "Người khác đang mở tunnel với tên này",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Chọn tên khác, hoặc chờ tên được trả lại. `details.expiresAt` cho biết khi nào lease của tunnel hiện tại kết thúc",
  "Another DNS record already uses that subdomain.":
    "Đã có một DNS record khác dùng subdomain này.",
  "The name already has a DNS record that NPort did not create. NPort never overwrites a record it cannot prove is its own":
    "Tên này đã có DNS record không phải do NPort tạo. NPort không bao giờ ghi đè một record mà nó không chứng minh được là của mình",
  "Choose another name. If you run this NPort server, remove the conflicting record":
    "Chọn tên khác. Nếu bạn tự chạy server NPort này, hãy xoá record bị trùng",
  "That tunnel's lease has expired.": "Lease của tunnel này đã hết hạn.",
  "The tunnel existed, but its lease ran out": "Tunnel từng tồn tại, nhưng lease của nó đã hết",
  "Start a new tunnel": "Mở một tunnel mới",
  "This version of NPort is no longer supported.": "Phiên bản NPort này không còn được hỗ trợ.",
  "Your nport is older than the oldest version this server accepts":
    "Bản nport của bạn cũ hơn phiên bản thấp nhất mà server này chấp nhận",
  "Run `nport --update`. It updates a copy you downloaded, or prints the Homebrew, apt, winget or npm command for a copy one of them installed. `details.minimumVersion` is the oldest version accepted":
    "Chạy `nport --update`. Nó cập nhật bản bạn tải về, hoặc in ra lệnh Homebrew, apt, winget hay npm cho bản cài qua một trong số đó. `details.minimumVersion` là phiên bản thấp nhất được chấp nhận",
  "This request needs a solved proof-of-work challenge.":
    "Request này cần một challenge proof-of-work đã giải.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Có request mở tunnel mà chưa giải challenge proof-of-work của server",
  "This is a bug in the client, not something you did. Upgrade nport. If you call the API yourself, fetch `/v1/challenge` first":
    "Đây là bug của client, không phải lỗi của bạn. Hãy cập nhật nport. Nếu bạn tự gọi API, hãy lấy `/v1/challenge` trước",
  "You are sending requests too fast.": "Bạn đang gửi request quá nhanh.",
  "Too many requests from your address in a short time":
    "Địa chỉ của bạn gửi quá nhiều request trong thời gian ngắn",
  "Wait, then try again. The `Retry-After` header says how long":
    "Chờ một lúc rồi thử lại. Header `Retry-After` cho biết cần chờ bao lâu",
  "You already have the maximum number of open tunnels.": "Bạn đã mở số tunnel tối đa.",
  "Each address may have only so many tunnels open at once, and yours is at the limit":
    "Mỗi địa chỉ chỉ được mở một số tunnel nhất định cùng lúc, và địa chỉ của bạn đã chạm giới hạn",
  "Close one of your open tunnels. Waiting will not help":
    "Đóng bớt một tunnel đang mở. Chờ cũng không giúp được gì",
  "You have created too many tunnels this hour.": "Bạn đã tạo quá nhiều tunnel trong giờ này.",
  "Too many tunnels created from your address in the last hour":
    "Địa chỉ của bạn đã tạo quá nhiều tunnel trong một giờ qua",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` says when the hourly count resets":
    "Chờ rồi thử lại. `Retry-After` cho biết cần chờ bao lâu, còn `details.resetAt` cho biết khi nào bộ đếm theo giờ được đặt lại",
  "The tunnel could not be created. Nothing was left behind.":
    "Không tạo được tunnel. Không có gì bị bỏ lại.",
  "Setup failed partway through, and NPort removed everything it had already created":
    "Quá trình tạo bị lỗi giữa chừng, và NPort đã xoá hết những gì đã kịp tạo",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Thử lại. Nếu vẫn lỗi, hãy báo lỗi kèm `requestId`",
  "Something went wrong on our side.": "Có lỗi xảy ra ở phía chúng tôi.",
  "The server hit an unexpected error. Its details are not shown, on purpose":
    "Server gặp lỗi ngoài dự kiến. Chi tiết lỗi được cố ý ẩn đi",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Thử lại. Nếu vẫn bị, hãy báo lỗi kèm `requestId`",
  "A request to Cloudflare failed.": "Một request gửi tới Cloudflare bị lỗi.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Request NPort gửi tới API của Cloudflare bị lỗi hoặc bị timeout",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Đợi một chút rồi thử lại. Nếu vẫn lỗi, hãy báo lỗi kèm `requestId`",
  "This NPort server is full. Try again shortly.":
    "Server NPort này đã đầy. Hãy thử lại sau một lát.",
  "This NPort server already has as many tunnels open as it can hold":
    "Server NPort này đã mở hết số tunnel nó chứa được",
  "Not something you did. Wait, then try again. The `Retry-After` header says how long":
    "Không phải lỗi của bạn. Chờ rồi thử lại. Header `Retry-After` cho biết cần chờ bao lâu",
  "Nothing is listening on that port.": "Chưa có gì chạy trên port này.",
  "No local server is accepting connections on the port you gave":
    "Không có server local nào nhận kết nối trên port bạn đưa",
  "Start your local server first. The port is checked before a tunnel is created, so none was wasted":
    "Hãy chạy server local trước. Port được kiểm tra trước khi tạo tunnel, nên chưa có tunnel nào bị phí",
  "That is not a valid port number.": "Số port này không hợp lệ.",
  "The port is not in `1..=65535`": "Port không nằm trong `1..=65535`",
  "Pass a port between 1 and 65535": "Truyền một port từ 1 đến 65535",
  "That backend address could not be understood.": "Không hiểu được địa chỉ backend này.",
  "`--backend` or `--registry` is not an `http`/`https` URL. Usually the scheme is missing":
    "`--backend` hoặc `--registry` không phải URL `http`/`https`. Thường là do thiếu scheme",
  "Fix the address. Nothing was sent, so retrying it unchanged fails the same way":
    "Sửa lại địa chỉ. Chưa có gì được gửi đi, nên thử lại y nguyên thì vẫn lỗi như cũ",
  "Your configuration file could not be read.": "Không đọc được file config của bạn.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` có tồn tại nhưng không parse được",
  "Fix the file or delete it. Its path is in `details`":
    "Sửa file hoặc xoá nó đi. Đường dẫn của file nằm trong `details`",
  "Your configuration file could not be written.": "Không ghi được file config của bạn.",
  "nport cannot write to the config directory": "nport không ghi được vào thư mục config",
  "Check permissions on `~/.nport`": "Kiểm tra quyền truy cập của `~/.nport`",
  "The nport CLI could not update itself.": "CLI nport không tự cập nhật được.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "Không tải được release mới nhất, release không khớp chữ ký, hoặc không thay được binary đang cài",
  "Try again later, or download the newest release yourself. The binary you have was not changed":
    "Thử lại sau, hoặc tự tải release mới nhất. Binary bạn đang có vẫn giữ nguyên",
  "No NPort server is available right now.": "Hiện không có server NPort nào sẵn sàng.",
  "Discovery found no listed server that answered and had capacity":
    "Khi dò tìm, không có server nào trong danh sách vừa phản hồi vừa còn capacity",
  "Try again shortly, or pass `--backend <url>` to use an NPort server directly":
    "Thử lại sau một lát, hoặc truyền `--backend <url>` để dùng thẳng một server NPort",
  "That NPort server did not answer.": "Server NPort đó không phản hồi.",
  "The client's check of the server's `GET /v1/meta` failed or timed out":
    "Client gọi `GET /v1/meta` của server để kiểm tra, nhưng bị lỗi hoặc timeout",
  "Usually temporary: nport moves on to the next server. It only fails when `--node` pinned this server":
    "Thường chỉ là tạm thời: nport sẽ chuyển sang server kế tiếp. Chỉ báo lỗi khi `--node` đã chỉ định đúng server này",
  "Could not find a Cloudflare edge address.": "Không tìm được địa chỉ edge của Cloudflare.",
  "No edge address resolved": "Không resolve được địa chỉ edge nào",
  "Check that DNS works on this machine. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853. The edge's own port is not used until this step succeeds":
    "Kiểm tra xem DNS trên máy này có hoạt động không. Cơ chế fallback DNS-over-TLS cần TCP outbound tới 1.1.1.1:853. Port riêng của edge chỉ được dùng sau khi bước này thành công",
  "Could not connect to the Cloudflare edge.": "Không kết nối được tới edge của Cloudflare.",
  "All edge addresses refused or timed out": "Mọi địa chỉ edge đều từ chối kết nối hoặc bị timeout",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so nport cannot work on a network that blocks it":
    "Cho phép UDP outbound tới port 7844. Hiện chưa có fallback qua TCP, nên nport không chạy được trên mạng chặn port này",
  "The Cloudflare edge refused this connection.": "Edge của Cloudflare từ chối kết nối này.",
  "Cloudflare's edge refused to register the tunnel connection":
    "Edge của Cloudflare từ chối đăng ký kết nối của tunnel",
  "If the edge saw a duplicate connection, nport retries on its own. Otherwise the tunnel's token has most likely expired, so start nport again":
    "Nếu edge thấy kết nối bị trùng, nport sẽ tự thử lại. Nếu không, nhiều khả năng token của tunnel đã hết hạn, hãy chạy lại nport",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort không hiểu response từ edge của Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport nhận được một message từ edge của Cloudflare mà nó không đọc được",
  "Cloudflare has probably changed its protocol. Upgrade NPort, and report it if that does not help":
    "Có lẽ Cloudflare đã đổi protocol. Hãy cập nhật NPort, và báo lỗi nếu vẫn không được",
  "The tunnel lost its connection and could not reconnect.":
    "Tunnel bị mất kết nối và không kết nối lại được.",
  "Every edge connection dropped, and nport ran out of reconnect attempts":
    "Mọi kết nối tới edge đều bị rớt, và nport đã hết lượt thử kết nối lại",
  "Check your network. The CLI exits with a non-zero status":
    "Kiểm tra mạng của bạn. CLI sẽ thoát với status khác 0",
  "Your local server refused or reset the request.":
    "Server local của bạn từ chối hoặc reset request.",
  "The local server refused or reset a proxied request":
    "Server local từ chối hoặc reset một request được proxy tới",
  "The tunnel is working. Check your local app":
    "Tunnel vẫn hoạt động bình thường. Hãy kiểm tra app local của bạn",
  "Shutdown took longer than expected.": "Quá trình tắt kéo dài hơn dự kiến.",
  "Shutting down cleanly took longer than its deadline":
    "Việc tắt gọn gàng mất nhiều thời gian hơn hạn cho phép",
  "Nothing to do. The lease still expires on the server":
    "Bạn không cần làm gì. Lease vẫn sẽ hết hạn trên server",
  "The local port to put online": "Port local cần đưa lên internet",
  "Send traffic to another machine on your network, by IP or name. Defaults to this machine":
    "Chuyển traffic tới máy khác trong mạng của bạn, theo IP hoặc tên. Mặc định là máy này",
  "The subdomain you want. Leave it out and nport picks one":
    "Subdomain bạn muốn dùng. Bỏ trống thì nport tự chọn",
  "Use a self-hosted control plane instead of the public one":
    "Dùng control plane self-hosted thay cho bản công khai",
  "The server list nport picks a server from. Ignored when `--backend` is set":
    "Danh sách server mà nport dùng để chọn server. Bị bỏ qua khi có `--backend`",
  "Use the NPort server with this id or domain instead of letting nport pick one":
    "Dùng server NPort có id hoặc domain này thay vì để nport tự chọn",
  "Run as an MCP server on stdin and stdout, so an AI assistant can open and close tunnels itself":
    "Chạy như một MCP server qua stdin và stdout, để trợ lý AI tự mở và đóng tunnel",
  "The language nport speaks: `en`, `es`, `vibe` (casual Vietnamese, used by default on a Vietnamese system) or `vi` (plain Vietnamese). Without it, nport goes by your environment":
    "Ngôn ngữ nport dùng: `en`, `es`, `vibe` (tiếng Việt kiểu thoải mái, mặc định trên máy cài tiếng Việt) hoặc `vi` (tiếng Việt thông thường). Không đặt thì nport theo môi trường của bạn",
  "Print only the tunnel's URL, for use in scripts": "Chỉ in URL của tunnel, để dùng trong script",
  "Update nport to the latest release. If Homebrew, apt, winget or npm installed it, nport prints that tool's update command instead":
    "Cập nhật nport lên release mới nhất. Nếu bạn cài bằng Homebrew, apt, winget hoặc npm, nport sẽ in lệnh cập nhật của công cụ đó",
  "Print version": "In phiên bản",
  "Print help": "In trợ giúp",
}
