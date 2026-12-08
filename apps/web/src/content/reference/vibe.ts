/** Error-code pages and the CLI reference in VN Viber, keyed by the English sentence (ADR-0107). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "Request body không hợp lệ.",
  "The body is not valid JSON, or does not match the schema":
    "Body không phải JSON hợp lệ, hoặc không khớp schema",
  "Upgrade the client. If an official build sends this, it is a bug":
    "Lên đời client đi. Build chính thức mà gửi kiểu này thì là bug đó",
  "That subdomain is not allowed.": "Subdomain này không xài được.",
  "The name breaks one of the subdomain rules": "Tên này phạm luật đặt subdomain",
  "Use 3–63 characters from `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule the name broke":
    "Xài 3–63 ký tự trong `a-z`, `0-9` và `-`, đầu với cuối phải là chữ hoặc số. `details.reason` chỉ ra tên phạm luật nào",
  "The proof-of-work solution is not valid.": "Lời giải proof-of-work không hợp lệ.",
  "The nonce does not solve the challenge, or the challenge's HMAC does not match":
    "Nonce không giải được challenge, hoặc HMAC của challenge không khớp",
  "Fetch a new challenge and solve it again. If this keeps happening, the client has a bug":
    "Lấy challenge mới rồi giải lại. Cứ bị hoài thì là client dính bug rồi",
  "The proof-of-work challenge has expired.": "Challenge proof-of-work hết hạn rồi.",
  "The challenge's validity window has passed": "Challenge quá thời gian hiệu lực rồi",
  "Fetch a new challenge": "Lấy challenge mới nha",
  "That subdomain is reserved.": "Subdomain này được giữ sẵn rồi, không lấy được.",
  "The name is on the reserved list": "Tên này nằm trong danh sách giữ sẵn",
  "Choose another name": "Chọn tên khác nha",
  "That owner token does not match this tunnel.": "Owner token này không khớp với tunnel.",
  "The request had no owner token for this tunnel, or had the wrong one":
    "Request không kèm owner token của tunnel này, hoặc kèm nhầm token",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Chỉ client tạo ra tunnel mới được sửa hay đóng nó. Dùng lại client đó, hoặc đợi tunnel hết hạn",
  "The server list refused to add your server.": "Danh sách server không chịu thêm server của bạn.",
  "Your server's domain proof is missing or wrong, or the server list could not reach your server's `/v1/meta`":
    "Server của bạn thiếu hoặc sai bằng chứng sở hữu domain, hoặc danh sách server không gọi tới được `/v1/meta` của server bạn",
  "Publish the `_nport-node` TXT record that proves you control your server's domain. `docs/SELF_HOSTING.md` in the NPort repository shows how. `details.reason` says which check failed":
    "Đăng TXT record `_nport-node` để chứng minh bạn nắm domain của server. Cách làm nằm trong `docs/SELF_HOSTING.md` ở repo NPort. `details.reason` nói rõ khâu kiểm tra nào toang",
  "No tunnel exists for that subdomain.": "Không có tunnel nào xài subdomain này.",
  "No tunnel with that name exists": "Không có tunnel nào tên vậy hết",
  "Nothing to do. It may have expired already": "Khỏi làm gì. Chắc nó hết hạn rồi",
  "That subdomain is in use.": "Subdomain này đang có người xài.",
  "Someone else has a tunnel on that name right now": "Có người khác đang mở tunnel với tên này",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Chọn tên khác, hoặc đợi tên được nhả ra. `details.expiresAt` cho biết lúc nào lease của tunnel hiện tại hết",
  "Another DNS record already uses that subdomain.": "Có DNS record khác chiếm subdomain này rồi.",
  "The name already has a DNS record that NPort did not create. NPort never overwrites a record it cannot prove is its own":
    "Tên này có sẵn DNS record mà NPort không tạo. NPort không bao giờ ghi đè record mà nó không chứng minh được là của mình",
  "Choose another name. If you run this NPort server, remove the conflicting record":
    "Chọn tên khác. Nếu bạn là người chạy server NPort này thì xoá record bị đụng đi",
  "That tunnel's lease has expired.": "Lease của tunnel này hết hạn rồi.",
  "The tunnel existed, but its lease ran out": "Tunnel có tồn tại, nhưng lease hết mất rồi",
  "Start a new tunnel": "Mở tunnel mới đi",
  "This version of NPort is no longer supported.": "Bản NPort này hết được hỗ trợ rồi.",
  "Your nport is older than the oldest version this server accepts":
    "nport của bạn cũ hơn bản thấp nhất mà server này còn nhận",
  "Run `nport --update`. It updates a copy you downloaded, or prints the Homebrew, apt, winget or npm command for a copy one of them installed. `details.minimumVersion` is the oldest version accepted":
    "Chạy `nport --update`. Bản tải tay thì nó tự lên đời, bản cài qua Homebrew, apt, winget hay npm thì nó in lệnh cho bạn chạy. `details.minimumVersion` là bản thấp nhất còn được nhận",
  "This request needs a solved proof-of-work challenge.":
    "Request này cần giải xong challenge proof-of-work.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Có request mở tunnel mà chưa giải challenge proof-of-work của server",
  "This is a bug in the client, not something you did. Upgrade nport. If you call the API yourself, fetch `/v1/challenge` first":
    "Bug của client, không phải lỗi của bạn. Lên đời nport đi. Nếu tự gọi API thì lấy `/v1/challenge` trước",
  "You are sending requests too fast.": "Bạn gửi request nhanh quá rồi.",
  "Too many requests from your address in a short time":
    "Địa chỉ của bạn bắn quá nhiều request trong thời gian ngắn",
  "Wait, then try again. The `Retry-After` header says how long":
    "Đợi chút rồi thử lại. Header `Retry-After` cho biết phải đợi bao lâu",
  "You already have the maximum number of open tunnels.": "Bạn mở đủ số tunnel tối đa rồi.",
  "Each address may have only so many tunnels open at once, and yours is at the limit":
    "Mỗi địa chỉ chỉ được mở chừng đó tunnel cùng lúc, và bạn chạm trần rồi",
  "Close one of your open tunnels. Waiting will not help":
    "Đóng bớt một tunnel đang mở. Ngồi đợi cũng không ăn thua đâu",
  "You have created too many tunnels this hour.": "Giờ này bạn tạo nhiều tunnel quá rồi.",
  "Too many tunnels created from your address in the last hour":
    "Địa chỉ của bạn tạo quá nhiều tunnel trong một giờ qua",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` says when the hourly count resets":
    "Đợi rồi thử lại. `Retry-After` cho biết phải đợi bao lâu, còn `details.resetAt` cho biết lúc nào bộ đếm theo giờ reset",
  "The tunnel could not be created. Nothing was left behind.":
    "Không tạo được tunnel. Không để lại rác gì hết.",
  "Setup failed partway through, and NPort removed everything it had already created":
    "Đang setup thì toang giữa chừng, và NPort đã dọn hết những gì lỡ tạo",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Thử lại đi. Vẫn lỗi thì báo kèm `requestId` nha",
  "Something went wrong on our side.": "Bên tụi mình bị lỗi rồi.",
  "The server hit an unexpected error. Its details are not shown, on purpose":
    "Server dính lỗi bất ngờ. Chi tiết được giấu đi, cố ý đó",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Thử lại đi. Vẫn bị thì báo kèm `requestId` nha",
  "A request to Cloudflare failed.": "Request gửi tới Cloudflare bị lỗi.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Request NPort gửi tới API của Cloudflare bị lỗi hoặc timeout",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Đợi xíu rồi thử lại. Vẫn lỗi thì báo kèm `requestId` nha",
  "This NPort server is full. Try again shortly.":
    "Server NPort này full rồi. Lát nữa thử lại nha.",
  "This NPort server already has as many tunnels open as it can hold":
    "Server NPort này đã mở hết số tunnel nó gánh được",
  "Not something you did. Wait, then try again. The `Retry-After` header says how long":
    "Không phải lỗi của bạn. Đợi rồi thử lại. Header `Retry-After` cho biết phải đợi bao lâu",
  "Nothing is listening on that port.": "Port này chưa có gì chạy hết.",
  "No local server is accepting connections on the port you gave":
    "Không có server local nào nhận kết nối ở port bạn đưa",
  "Start your local server first. The port is checked before a tunnel is created, so none was wasted":
    "Bật server local lên trước đã. Port được check trước khi tạo tunnel, nên chưa tốn tunnel nào",
  "That is not a valid port number.": "Số port này không hợp lệ.",
  "The port is not in `1..=65535`": "Port không nằm trong `1..=65535`",
  "Pass a port between 1 and 65535": "Đưa port từ 1 tới 65535 thôi",
  "That backend address could not be understood.": "Địa chỉ backend này đọc không hiểu.",
  "`--backend` or `--registry` is not an `http`/`https` URL. Usually the scheme is missing":
    "`--backend` hoặc `--registry` không phải URL `http`/`https`. Thường là quên scheme",
  "Fix the address. Nothing was sent, so retrying it unchanged fails the same way":
    "Sửa lại địa chỉ đi. Chưa có gì được gửi, nên thử lại y chang thì vẫn lỗi y chang",
  "Your configuration file could not be read.": "Không đọc được file config của bạn.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` có đó mà parse không được",
  "Fix the file or delete it. Its path is in `details`":
    "Sửa file hoặc xoá luôn. Đường dẫn nằm trong `details`",
  "Your configuration file could not be written.": "Không ghi được file config của bạn.",
  "nport cannot write to the config directory": "nport không ghi vào thư mục config được",
  "Check permissions on `~/.nport`": "Check lại quyền của `~/.nport`",
  "The nport CLI could not update itself.": "CLI nport không tự lên đời được.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "Không tải được release mới nhất, release không khớp chữ ký, hoặc không thay được binary đang cài",
  "Try again later, or download the newest release yourself. The binary you have was not changed":
    "Lát thử lại, hoặc tự tải release mới nhất về. Binary bạn đang có vẫn y nguyên",
  "No NPort server is available right now.": "Giờ chưa có server NPort nào rảnh.",
  "Discovery found no listed server that answered and had capacity":
    "Dò một vòng mà không có server nào trong danh sách vừa trả lời vừa còn capacity",
  "Try again shortly, or pass `--backend <url>` to use an NPort server directly":
    "Lát thử lại, hoặc truyền `--backend <url>` để xài thẳng một server NPort",
  "That NPort server did not answer.": "Server NPort đó không trả lời.",
  "The client's check of the server's `GET /v1/meta` failed or timed out":
    "Client gọi `GET /v1/meta` của server để check mà bị lỗi hoặc timeout",
  "Usually temporary: nport moves on to the next server. It only fails when `--node` pinned this server":
    "Thường chỉ chập chờn chút: nport sẽ nhảy qua server kế. Chỉ báo lỗi khi `--node` ghim đúng server này",
  "Could not find a Cloudflare edge address.": "Không tìm ra địa chỉ edge của Cloudflare.",
  "No edge address resolved": "Không resolve được địa chỉ edge nào",
  "Check that DNS works on this machine. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853. The edge's own port is not used until this step succeeds":
    "Check xem DNS trên máy này có chạy không. Fallback DNS-over-TLS cần TCP outbound tới 1.1.1.1:853. Port riêng của edge chưa đụng tới khi bước này chưa xong",
  "Could not connect to the Cloudflare edge.": "Không kết nối được tới edge của Cloudflare.",
  "All edge addresses refused or timed out": "Địa chỉ edge nào cũng từ chối hoặc timeout",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so nport cannot work on a network that blocks it":
    "Mở UDP outbound tới port 7844. Hiện chưa có fallback qua TCP, nên mạng nào chặn port này thì nport chịu thua",
  "The Cloudflare edge refused this connection.": "Edge của Cloudflare từ chối kết nối này.",
  "Cloudflare's edge refused to register the tunnel connection":
    "Edge của Cloudflare không chịu đăng ký kết nối của tunnel",
  "If the edge saw a duplicate connection, nport retries on its own. Otherwise the tunnel's token has most likely expired, so start nport again":
    "Nếu edge thấy kết nối bị trùng thì nport tự thử lại. Còn không thì nhiều khả năng token của tunnel hết hạn rồi, chạy lại nport đi",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort đọc không hiểu response từ edge của Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport nhận một message từ edge của Cloudflare mà đọc không ra",
  "Cloudflare has probably changed its protocol. Upgrade NPort, and report it if that does not help":
    "Chắc Cloudflare đổi protocol rồi. Lên đời NPort, vẫn không được thì báo lỗi giúp tụi mình nha",
  "The tunnel lost its connection and could not reconnect.":
    "Tunnel rớt kết nối và không nối lại được.",
  "Every edge connection dropped, and nport ran out of reconnect attempts":
    "Mọi kết nối tới edge đều rớt, và nport đã hết lượt thử nối lại",
  "Check your network. The CLI exits with a non-zero status":
    "Check lại mạng đi. CLI sẽ thoát với status khác 0",
  "Your local server refused or reset the request.":
    "Server local của bạn từ chối hoặc reset request.",
  "The local server refused or reset a proxied request":
    "Server local từ chối hoặc reset một request được proxy tới",
  "The tunnel is working. Check your local app": "Tunnel vẫn ngon. Check lại app local của bạn",
  "Shutdown took longer than expected.": "Tắt hơi lâu hơn dự kiến.",
  "Shutting down cleanly took longer than its deadline":
    "Tắt êm mất nhiều thời gian hơn deadline cho phép",
  "Nothing to do. The lease still expires on the server":
    "Khỏi làm gì. Lease trên server vẫn tự hết hạn",
  "The local port to put online": "Port local muốn đưa lên mạng",
  "Send traffic to another machine on your network, by IP or name. Defaults to this machine":
    "Đẩy traffic qua máy khác trong mạng của bạn, bằng IP hoặc tên. Mặc định là máy này",
  "The subdomain you want. Leave it out and nport picks one":
    "Subdomain bạn muốn. Bỏ trống thì nport tự chọn cho",
  "Use a self-hosted control plane instead of the public one":
    "Xài control plane self-hosted thay cho bản công khai",
  "The server list nport picks a server from. Ignored when `--backend` is set":
    "Danh sách server mà nport bốc server từ đó ra. Có `--backend` thì cái này bị bỏ qua",
  "Use the NPort server with this id or domain instead of letting nport pick one":
    "Xài server NPort có id hoặc domain này, khỏi để nport tự chọn",
  "Run as an MCP server on stdin and stdout, so an AI assistant can open and close tunnels itself":
    "Chạy thành MCP server qua stdin với stdout, cho trợ lý AI tự mở tự đóng tunnel",
  "The language nport speaks: `en`, `es`, `vibe` (casual Vietnamese, used by default on a Vietnamese system) or `vi` (plain Vietnamese). Without it, nport goes by your environment":
    "Ngôn ngữ nport nói: `en`, `es`, `vibe` (tiếng Việt kiểu chill, mặc định trên máy tiếng Việt) hoặc `vi` (tiếng Việt thông thường). Không đặt thì nport theo môi trường của bạn",
  "Print only the tunnel's URL, for use in scripts": "Chỉ in URL của tunnel, để xài trong script",
  "Update nport to the latest release. If Homebrew, apt, winget or npm installed it, nport prints that tool's update command instead":
    "Lên đời nport lên release mới nhất. Nếu cài bằng Homebrew, apt, winget hay npm thì nport in lệnh update của tool đó",
  "Print version": "In phiên bản",
  "Print help": "In trợ giúp",
}
