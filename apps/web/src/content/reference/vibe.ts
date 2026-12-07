/** Error-code pages and the CLI reference in VN Viber, keyed by the English sentence (ADR-0104). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "Request body không hợp lệ.",
  "Body is not valid JSON, or fails schema validation":
    "Body không phải JSON hợp lệ, hoặc không qua được kiểm tra schema",
  "Upgrade the client; this is a bug if it happens from an official build":
    "Lên đời client đi; nếu build chính thức mà bị vậy thì là bug đó",
  "That subdomain is not allowed.": "Subdomain đó không được phép.",
  "The name breaks one of the subdomain rules": "Tên này phạm một luật đặt subdomain",
  "Choose a name of 3–63 characters — `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule it broke":
    "Chọn tên dài 3–63 ký tự — `a-z`, `0-9` và `-`, mở đầu và kết thúc bằng chữ hoặc số. `details.reason` nói rõ nó phạm luật nào",
  "The proof-of-work solution is not valid.": "Lời giải proof-of-work không hợp lệ.",
  "Nonce does not satisfy the challenge, or the challenge HMAC does not verify":
    "Nonce không đạt challenge, hoặc HMAC của challenge không khớp",
  "Re-fetch a challenge and re-solve; a client bug if repeated":
    "Lấy challenge mới rồi giải lại; bị hoài thì là bug của client",
  "The proof-of-work challenge has expired.": "Challenge proof-of-work hết hạn rồi.",
  "Challenge is past its validity window": "Challenge đã quá thời gian hiệu lực",
  "Fetch a new challenge": "Lấy challenge mới đi",
  "That subdomain is reserved.": "Subdomain đó có người đặt gạch rồi.",
  "Name is on the reserved list": "Tên này nằm trong danh sách giữ chỗ",
  "Choose another name": "Chọn tên khác nha",
  "That owner token does not match this tunnel.": "Owner token đó không khớp với tunnel này.",
  "The request did not carry this tunnel's owner token, or carried a different one":
    "Request không mang owner token của tunnel này, hoặc mang token khác",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Chỉ client đã tạo tunnel mới được sửa hay đóng nó. Xài client đó, hoặc đợi tunnel hết giờ",
  "The registry refused this node registration.": "Registry từ chối đăng ký node này.",
  "The node's domain proof is missing or wrong, or the registry could not reach the node's `/v1/meta`":
    "Bằng chứng domain của node bị thiếu hoặc sai, hoặc registry với không tới `/v1/meta` của node",
  "Publish the `_nport-node` TXT record that proves you control the node's domain (`docs/SELF_HOSTING.md` in the NPort repository). `details.reason` says which check failed":
    "Đăng TXT record `_nport-node` để chứng minh bạn nắm domain của node (`docs/SELF_HOSTING.md` trong repo NPort). `details.reason` nói rõ khâu kiểm nào toang",
  "No tunnel exists for that subdomain.": "Không có tunnel nào cho subdomain đó.",
  "No tunnel with that name exists": "Không có tunnel nào tên vậy hết",
  "Nothing to do; it may already have expired": "Khỏi làm gì; chắc nó hết giờ rồi",
  "That subdomain is currently in use.": "Subdomain đó đang có người xài.",
  "Someone else has a tunnel on that name right now":
    "Người khác đang có tunnel trên tên này ngay lúc này",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Chọn tên khác, hoặc đợi tới khi nó trống. `details.expiresAt` nói lúc nào lease của tunnel hiện tại hết",
  "A conflicting DNS record exists for that subdomain.":
    "Subdomain đó đang có DNS record đụng hàng.",
  "That name already has a DNS record NPort did not create, and NPort never overwrites a record it cannot prove is its own":
    "Tên này đã có DNS record mà NPort không tạo, và NPort không bao giờ ghi đè record nó không chứng minh được là của mình",
  "Choose another name. If you run this node, remove the conflicting record":
    "Chọn tên khác. Nếu bạn là người chạy node này, xoá record đụng hàng đi",
  "That tunnel's lease has expired.": "Tunnel đó hết lease rồi.",
  "The tunnel existed, but its lease ran out": "Tunnel từng tồn tại, nhưng lease của nó hết rồi",
  "Start a new tunnel": "Mở tunnel mới đi",
  "This version of NPort is no longer supported.": "Phiên bản NPort này không còn được hỗ trợ.",
  "Your nport is older than the oldest version this server accepts":
    "nport của bạn cũ hơn bản cũ nhất mà server này chịu nhận",
  "Upgrade with `npm i -g nport@latest`. `details.minimumVersion` is the oldest version accepted":
    "Lên đời bằng `npm i -g nport@latest`. `details.minimumVersion` là bản cũ nhất còn được nhận",
  "This request requires a proof-of-work challenge.":
    "Request này cần giải challenge proof-of-work.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Có người xin tạo tunnel mà không giải challenge proof-of-work của server",
  "A client bug, not something you did: upgrade nport. API clients fetch `/v1/challenge` first":
    "Bug của client chứ không phải lỗi của bạn: lên đời nport đi. API client thì lấy `/v1/challenge` trước",
  "Too many requests. Please slow down.": "Spam request dữ quá rồi. Chậm lại xíu nha.",
  "Too many requests from your address in a short time":
    "Địa chỉ của bạn gửi quá nhiều request trong thời gian ngắn",
  "Wait, then try again. The `Retry-After` header says how long":
    "Đợi chút rồi thử lại. Header `Retry-After` nói đợi bao lâu",
  "You already have the maximum number of open tunnels.":
    "Bạn đang mở tối đa số tunnel được phép rồi.",
  "You already have the most tunnels allowed open at once from your address":
    "Địa chỉ của bạn đang mở đủ số tunnel tối đa cùng lúc rồi",
  "Close one of your open tunnels. Waiting will not help":
    "Đóng bớt một tunnel đang mở. Ngồi đợi cũng không ăn thua",
  "You have created too many tunnels this hour.": "Giờ này bạn tạo tunnel hơi bị nhiều rồi.",
  "Too many tunnels created from your address in the last hour":
    "Địa chỉ của bạn tạo quá nhiều tunnel trong một tiếng vừa qua",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` when the hourly count resets":
    "Đợi chút rồi thử lại. `Retry-After` nói đợi bao lâu, còn `details.resetAt` nói lúc nào bộ đếm theo giờ reset",
  "The tunnel could not be created. Nothing was left behind.":
    "Tạo tunnel không nổi. Không sót lại gì đâu.",
  "Setting up the tunnel failed partway, and everything already created was cleaned up":
    "Dựng tunnel toang giữa chừng, và mọi thứ đã tạo đều được dọn sạch",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Thử lại đi. Nếu vẫn toang hoài thì báo lỗi kèm `requestId`",
  "Something went wrong on our side.": "Bên tụi mình có gì đó toang rồi.",
  "An unexpected error on the server. Its details are never shown, on purpose":
    "Server gặp lỗi bất ngờ. Chi tiết không bao giờ được hiện ra, cố ý vậy đó",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Thử lại đi. Nếu vẫn bị hoài thì báo lỗi kèm `requestId`",
  "An upstream provider request failed.": "Request tới nhà cung cấp upstream bị toang.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Một request NPort gửi tới API của Cloudflare bị lỗi hoặc dính timeout",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Lát thử lại nha. Nếu vẫn toang hoài thì báo lỗi kèm `requestId`",
  "NPort is at capacity. Please try again shortly.":
    "NPort hết capacity rồi, đông như hội. Lát thử lại nha.",
  "This NPort server already has as many tunnels open as it can hold":
    "Server NPort này đang mở đủ số tunnel nó gánh được rồi",
  "Not something you did. Wait, then try again; the `Retry-After` header says how long":
    "Không phải tại bạn. Đợi chút rồi thử lại; header `Retry-After` nói đợi bao lâu",
  "Nothing is listening on that port.": "Port đó vắng tanh, không có ai nghe hết.",
  "Nothing is listening on the requested port": "Không có gì đang nghe ở port bạn yêu cầu",
  "Start the local server first. Checked **before** provisioning, so no tunnel is wasted":
    "Bật server local lên trước đã. Kiểm **trước** khi dựng tunnel, nên không phí tunnel nào",
  "That is not a valid port number.": "Đó đâu phải số port hợp lệ.",
  "Port is not in `1..=65535`": "Port không nằm trong `1..=65535`",
  "Fix the argument": "Sửa lại argument đi",
  "That backend address could not be understood.": "Địa chỉ backend đó đọc không hiểu.",
  "`--backend` or `--registry` is not an `http`/`https` URL — a missing scheme is the usual cause":
    "`--backend` hoặc `--registry` không phải URL `http`/`https` — thường là do thiếu scheme",
  "Fix the address; nothing was sent, so retrying it unchanged fails the same way":
    "Sửa lại địa chỉ; chưa có gì được gửi đi, nên thử lại y nguyên thì vẫn toang y chang",
  "Your configuration file could not be read.": "File config của bạn đọc không được.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` có đó nhưng parse không nổi",
  "Fix or delete it; the path is in `details`": "Sửa hoặc xoá nó đi; đường dẫn nằm trong `details`",
  "Your configuration file could not be written.": "File config của bạn ghi không được.",
  "Cannot write the config directory": "Không ghi được vào thư mục config",
  "Check permissions on `~/.nport`": "Kiểm tra quyền của `~/.nport`",
  "The nport CLI could not update itself.": "CLI nport lên đời không nổi.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "Release mới nhất tải không về, chữ ký không khớp, hoặc không thay được binary đang cài",
  "Try again later, or download the newest release by hand; the binary you have is unchanged":
    "Lát thử lại, hoặc tự tải release mới nhất về; binary bạn đang có vẫn y nguyên",
  "No NPort node is available right now.": "Giờ không có node NPort nào rảnh.",
  "Discovery found no listed node that answered and had capacity":
    "Dò hoài không thấy node nào trong danh sách vừa trả lời vừa còn capacity",
  "Try again shortly, or pass `--backend <url>` to use a node directly":
    "Lát thử lại, hoặc truyền `--backend <url>` để xài thẳng một node",
  "That NPort node did not answer.": "Node NPort đó gọi hoài không bắt máy.",
  "The client's own probe of a node's `GET /v1/meta` failed or timed out":
    "Client tự gọi thử `GET /v1/meta` của một node mà bị lỗi hoặc dính timeout",
  "Usually transient, and nport moves on to the next node. Only fatal when `--node` pinned this one":
    "Thường chỉ thoáng qua thôi, và nport tự chuyển qua node kế tiếp. Chỉ chết hẳn khi `--node` đã ghim node này",
  "Could not find a Cloudflare edge address.": "Tìm không ra địa chỉ edge của Cloudflare.",
  "No edge address resolved": "Không phân giải được địa chỉ edge nào",
  "Check DNS resolution. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853, and the edge's own port is not reached until this step succeeds":
    "Kiểm tra phân giải DNS. Đường lùi DNS-over-TLS cần TCP ra ngoài tới 1.1.1.1:853, và port của edge chưa được đụng tới chừng nào bước này chưa xong",
  "Could not connect to the Cloudflare edge.": "Không kết nối được tới edge của Cloudflare.",
  "All edge addresses refused or timed out": "Mọi địa chỉ edge đều từ chối hoặc dính timeout",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so a network that blocks it cannot be worked around client-side":
    "Mở UDP ra ngoài tới port 7844. Chưa có đường lùi TCP, nên mạng mà chặn nó thì phía client hết cách lách",
  "The Cloudflare edge refused this connection.": "Edge của Cloudflare từ chối kết nối này.",
  "Cloudflare's edge refused to register the tunnel connection":
    "Edge của Cloudflare từ chối đăng ký kết nối của tunnel",
  "A duplicate connection is retried automatically. Otherwise the tunnel's token has most likely expired: start nport again":
    "Kết nối bị trùng thì được tự thử lại. Còn không thì nhiều khả năng token của tunnel hết hạn rồi: chạy lại nport đi",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort đọc không hiểu response của edge Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport nhận được một tin nhắn từ edge của Cloudflare mà nó đọc không nổi",
  "**Likely a Cloudflare protocol change.** Upgrade NPort; if that does not help, report it":
    "**Nhiều khả năng Cloudflare đổi giao thức.** Lên đời NPort đi; vẫn không ăn thua thì báo lỗi giùm",
  "The tunnel connection was lost and could not be re-established.":
    "Kết nối tunnel bị đứt và không nối lại được.",
  "All edge connections dropped and reconnection was exhausted":
    "Mọi kết nối tới edge đều rớt và đã hết lượt nối lại",
  "Check the network; the CLI exits non-zero": "Kiểm tra mạng; CLI thoát với mã khác 0",
  "Your local server refused or reset the request.":
    "Server local của bạn vừa phũ hoặc reset request.",
  "The local server refused or reset a proxied request":
    "Server local từ chối hoặc reset một request được proxy tới",
  "The tunnel is fine; the local app is not": "Tunnel vẫn ngon; app local mới là đứa có vấn đề",
  "Shutdown took longer than expected.": "Tắt lâu hơn dự kiến.",
  "Graceful shutdown exceeded its deadline": "Tắt êm đã vượt quá hạn chót",
  "Informational; the lease still expires server-side":
    "Chỉ để biết thôi; lease vẫn hết hạn phía server",
  "The local port to expose": "Port trên máy cần đưa lên mạng",
  "The host to forward to: an IP or a name on your network. Defaults to this machine":
    "Host để chuyển tới: một IP hoặc một tên máy trong mạng của bạn. Mặc định là máy này",
  "The subdomain to claim. Omit to have one generated":
    "Subdomain muốn xí. Bỏ trống là máy đặt tên giùm",
  "The control plane to use. For a self-hosted deployment instead of the public one":
    "Control plane muốn xài. Dành cho bản deploy self-hosted thay vì bản công cộng",
  "The node directory to discover through. Ignored when `--backend` is given":
    "Node directory để dò. Bị bỏ qua khi đã có `--backend`",
  "Pin a specific node by id, instead of letting nport choose":
    "Ghim một node cụ thể theo id, thay vì để nport tự chọn",
  "Interface language: `en`, `es`, `vibe` (playful Vietnamese, the default on a Vietnamese locale), or `vi` (plain Vietnamese). Detected from the environment when omitted":
    "Ngôn ngữ giao diện: `en`, `es`, `vibe` (tiếng Việt lầy lội, mặc định khi locale là tiếng Việt), hoặc `vi` (tiếng Việt nghiêm túc). Bỏ trống thì tự dò từ môi trường",
  "Print the tunnel's URL and nothing else. For scripts":
    "Chỉ in URL của tunnel, ngoài ra không gì hết. Dành cho script",
  "Update nport to the newest release. A Homebrew, apt, winget or npm install is told its own command":
    "Lên đời nport lên release mới nhất. Cài bằng Homebrew, apt, winget hay npm thì được chỉ lệnh riêng của nó",
  "Print version": "In phiên bản",
  "Print help": "In trợ giúp",
}
