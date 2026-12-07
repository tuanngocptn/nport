/** Error-code pages and the CLI reference in plain Vietnamese, keyed by the English sentence (ADR-0104). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "Nội dung yêu cầu không hợp lệ.",
  "Body is not valid JSON, or fails schema validation":
    "Nội dung không phải JSON hợp lệ, hoặc không qua được bước kiểm tra lược đồ",
  "Upgrade the client; this is a bug if it happens from an official build":
    "Hãy nâng cấp ứng dụng khách; nếu lỗi này xảy ra với bản chính thức thì đó là lỗi phần mềm",
  "That subdomain is not allowed.": "Tên miền con đó không được phép.",
  "The name breaks one of the subdomain rules": "Tên vi phạm một trong các quy tắc về tên miền con",
  "Choose a name of 3–63 characters — `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule it broke":
    "Hãy chọn một tên dài 3–63 ký tự — gồm `a-z`, `0-9` và `-`, bắt đầu và kết thúc bằng chữ cái hoặc chữ số. `details.reason` cho biết quy tắc bị vi phạm",
  "The proof-of-work solution is not valid.": "Lời giải proof-of-work không hợp lệ.",
  "Nonce does not satisfy the challenge, or the challenge HMAC does not verify":
    "Nonce không thỏa mãn thử thách, hoặc HMAC của thử thách không xác minh được",
  "Re-fetch a challenge and re-solve; a client bug if repeated":
    "Hãy lấy lại thử thách và giải lại; nếu lặp lại thì đó là lỗi của ứng dụng khách",
  "The proof-of-work challenge has expired.": "Thử thách proof-of-work đã hết hạn.",
  "Challenge is past its validity window": "Thử thách đã quá thời gian hiệu lực",
  "Fetch a new challenge": "Hãy lấy một thử thách mới",
  "That subdomain is reserved.": "Tên miền con đó đã được dành riêng.",
  "Name is on the reserved list": "Tên nằm trong danh sách dành riêng",
  "Choose another name": "Hãy chọn tên khác",
  "That owner token does not match this tunnel.": "Token chủ sở hữu không khớp với đường hầm này.",
  "The request did not carry this tunnel's owner token, or carried a different one":
    "Yêu cầu không mang token chủ sở hữu của đường hầm này, hoặc mang một token khác",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Chỉ ứng dụng khách đã tạo đường hầm mới có thể thay đổi hoặc đóng nó. Hãy dùng ứng dụng khách đó, hoặc chờ đường hầm hết hạn",
  "The registry refused this node registration.": "Danh bạ node đã từ chối đăng ký node này.",
  "The node's domain proof is missing or wrong, or the registry could not reach the node's `/v1/meta`":
    "Bằng chứng tên miền của node bị thiếu hoặc sai, hoặc danh bạ không truy cập được `/v1/meta` của node",
  "Publish the `_nport-node` TXT record that proves you control the node's domain (`docs/SELF_HOSTING.md` in the NPort repository). `details.reason` says which check failed":
    "Hãy công bố bản ghi TXT `_nport-node` chứng minh bạn kiểm soát tên miền của node (`docs/SELF_HOSTING.md` trong kho mã NPort). `details.reason` cho biết bước kiểm tra nào thất bại",
  "No tunnel exists for that subdomain.": "Không có đường hầm nào cho tên miền con đó.",
  "No tunnel with that name exists": "Không tồn tại đường hầm nào mang tên đó",
  "Nothing to do; it may already have expired": "Không cần làm gì; có thể đường hầm đã hết hạn",
  "That subdomain is currently in use.": "Tên miền con đó đang được sử dụng.",
  "Someone else has a tunnel on that name right now":
    "Hiện có người khác đang dùng tên đó cho một đường hầm",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Hãy chọn tên khác, hoặc chờ đến khi tên được giải phóng. `details.expiresAt` cho biết khi nào thời hạn của đường hầm hiện tại kết thúc",
  "A conflicting DNS record exists for that subdomain.":
    "Đã tồn tại một bản ghi DNS xung đột cho tên miền con đó.",
  "That name already has a DNS record NPort did not create, and NPort never overwrites a record it cannot prove is its own":
    "Tên đó đã có một bản ghi DNS không do NPort tạo, và NPort không bao giờ ghi đè một bản ghi mà nó không chứng minh được là của mình",
  "Choose another name. If you run this node, remove the conflicting record":
    "Hãy chọn tên khác. Nếu bạn vận hành node này, hãy xóa bản ghi xung đột",
  "That tunnel's lease has expired.": "Thời hạn của đường hầm đó đã hết.",
  "The tunnel existed, but its lease ran out":
    "Đường hầm đã từng tồn tại, nhưng thời hạn của nó đã hết",
  "Start a new tunnel": "Hãy khởi động một đường hầm mới",
  "This version of NPort is no longer supported.": "Phiên bản NPort này không còn được hỗ trợ.",
  "Your nport is older than the oldest version this server accepts":
    "Bản nport của bạn cũ hơn phiên bản cũ nhất mà máy chủ này chấp nhận",
  "Upgrade with `npm i -g nport@latest`. `details.minimumVersion` is the oldest version accepted":
    "Hãy nâng cấp bằng `npm i -g nport@latest`. `details.minimumVersion` là phiên bản cũ nhất được chấp nhận",
  "This request requires a proof-of-work challenge.":
    "Yêu cầu này cần một thử thách proof-of-work.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Một đường hầm đã được yêu cầu mà chưa giải thử thách proof-of-work của máy chủ",
  "A client bug, not something you did: upgrade nport. API clients fetch `/v1/challenge` first":
    "Đây là lỗi của ứng dụng khách, không phải do bạn: hãy nâng cấp nport. Ứng dụng khách API cần lấy `/v1/challenge` trước",
  "Too many requests. Please slow down.": "Quá nhiều yêu cầu. Vui lòng giảm tốc độ.",
  "Too many requests from your address in a short time":
    "Quá nhiều yêu cầu từ địa chỉ của bạn trong thời gian ngắn",
  "Wait, then try again. The `Retry-After` header says how long":
    "Hãy chờ, rồi thử lại. Header `Retry-After` cho biết cần chờ bao lâu",
  "You already have the maximum number of open tunnels.": "Bạn đã mở số đường hầm tối đa.",
  "You already have the most tunnels allowed open at once from your address":
    "Địa chỉ của bạn đã mở số đường hầm tối đa được phép cùng lúc",
  "Close one of your open tunnels. Waiting will not help":
    "Hãy đóng một trong các đường hầm đang mở. Chờ đợi sẽ không giúp được gì",
  "You have created too many tunnels this hour.": "Bạn đã tạo quá nhiều đường hầm trong giờ này.",
  "Too many tunnels created from your address in the last hour":
    "Quá nhiều đường hầm được tạo từ địa chỉ của bạn trong một giờ qua",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` when the hourly count resets":
    "Hãy chờ, rồi thử lại. `Retry-After` cho biết cần chờ bao lâu, và `details.resetAt` cho biết khi nào bộ đếm theo giờ được đặt lại",
  "The tunnel could not be created. Nothing was left behind.":
    "Không thể tạo đường hầm. Không có gì bị để lại.",
  "Setting up the tunnel failed partway, and everything already created was cleaned up":
    "Quá trình thiết lập đường hầm thất bại giữa chừng, và mọi thứ đã tạo đều đã được dọn dẹp",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Hãy thử lại. Nếu vẫn tiếp tục thất bại, hãy báo lỗi kèm `requestId`",
  "Something went wrong on our side.": "Đã có sự cố từ phía chúng tôi.",
  "An unexpected error on the server. Its details are never shown, on purpose":
    "Một lỗi không mong đợi trên máy chủ. Chi tiết của lỗi được cố ý không bao giờ hiển thị",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Hãy thử lại. Nếu lỗi vẫn tiếp diễn, hãy báo lỗi kèm `requestId`",
  "An upstream provider request failed.": "Một yêu cầu tới nhà cung cấp thượng nguồn đã thất bại.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Một yêu cầu NPort gửi tới API của Cloudflare đã thất bại hoặc hết thời gian chờ",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Hãy thử lại sau giây lát. Nếu vẫn tiếp tục thất bại, hãy báo lỗi kèm `requestId`",
  "NPort is at capacity. Please try again shortly.":
    "NPort đã đạt giới hạn công suất. Vui lòng thử lại sau ít phút.",
  "This NPort server already has as many tunnels open as it can hold":
    "Máy chủ NPort này đã mở số đường hầm tối đa mà nó có thể đảm nhận",
  "Not something you did. Wait, then try again; the `Retry-After` header says how long":
    "Không phải do bạn. Hãy chờ, rồi thử lại; header `Retry-After` cho biết cần chờ bao lâu",
  "Nothing is listening on that port.": "Không có gì đang lắng nghe trên cổng đó.",
  "Nothing is listening on the requested port": "Không có gì đang lắng nghe trên cổng được yêu cầu",
  "Start the local server first. Checked **before** provisioning, so no tunnel is wasted":
    "Hãy khởi động máy chủ cục bộ trước. Việc kiểm tra diễn ra **trước** khi cấp phát, nên không đường hầm nào bị lãng phí",
  "That is not a valid port number.": "Đó không phải là số cổng hợp lệ.",
  "Port is not in `1..=65535`": "Cổng không nằm trong khoảng `1..=65535`",
  "Fix the argument": "Hãy sửa đối số",
  "That backend address could not be understood.": "Không thể hiểu địa chỉ backend đó.",
  "`--backend` or `--registry` is not an `http`/`https` URL — a missing scheme is the usual cause":
    "`--backend` hoặc `--registry` không phải là URL `http`/`https` — nguyên nhân thường gặp là thiếu scheme",
  "Fix the address; nothing was sent, so retrying it unchanged fails the same way":
    "Hãy sửa địa chỉ; chưa có gì được gửi đi, nên thử lại mà không thay đổi sẽ thất bại theo cùng một cách",
  "Your configuration file could not be read.": "Không thể đọc tệp cấu hình của bạn.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` tồn tại nhưng không phân tích được",
  "Fix or delete it; the path is in `details`":
    "Hãy sửa hoặc xóa tệp; đường dẫn có trong `details`",
  "Your configuration file could not be written.": "Không thể ghi tệp cấu hình của bạn.",
  "Cannot write the config directory": "Không thể ghi vào thư mục cấu hình",
  "Check permissions on `~/.nport`": "Hãy kiểm tra quyền truy cập của `~/.nport`",
  "The nport CLI could not update itself.": "CLI nport không thể tự cập nhật.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "Không tải được bản phát hành mới nhất, bản đó không khớp chữ ký, hoặc không thể thay thế tệp thực thi đã cài",
  "Try again later, or download the newest release by hand; the binary you have is unchanged":
    "Hãy thử lại sau, hoặc tải bản phát hành mới nhất thủ công; tệp thực thi bạn đang có không bị thay đổi",
  "No NPort node is available right now.": "Hiện không có node NPort nào khả dụng.",
  "Discovery found no listed node that answered and had capacity":
    "Quá trình phát hiện không tìm thấy node nào trong danh sách vừa phản hồi vừa còn chỗ",
  "Try again shortly, or pass `--backend <url>` to use a node directly":
    "Hãy thử lại sau ít phút, hoặc truyền `--backend <url>` để dùng trực tiếp một node",
  "That NPort node did not answer.": "Node NPort đó không phản hồi.",
  "The client's own probe of a node's `GET /v1/meta` failed or timed out":
    "Lần thăm dò `GET /v1/meta` của một node do chính ứng dụng khách thực hiện đã thất bại hoặc hết thời gian chờ",
  "Usually transient, and nport moves on to the next node. Only fatal when `--node` pinned this one":
    "Thường chỉ là tạm thời, và nport sẽ chuyển sang node tiếp theo. Chỉ gây dừng hẳn khi `--node` đã cố định node này",
  "Could not find a Cloudflare edge address.": "Không tìm được địa chỉ mạng biên Cloudflare.",
  "No edge address resolved": "Không phân giải được địa chỉ mạng biên nào",
  "Check DNS resolution. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853, and the edge's own port is not reached until this step succeeds":
    "Hãy kiểm tra việc phân giải DNS. Phương án dự phòng DNS-over-TLS cần kết nối TCP đi ra tới 1.1.1.1:853, và cổng của chính mạng biên chỉ được kết nối khi bước này thành công",
  "Could not connect to the Cloudflare edge.": "Không thể kết nối tới mạng biên Cloudflare.",
  "All edge addresses refused or timed out":
    "Mọi địa chỉ mạng biên đều từ chối hoặc hết thời gian chờ",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so a network that blocks it cannot be worked around client-side":
    "Hãy cho phép UDP đi ra tới cổng 7844. Hiện chưa có phương án dự phòng qua TCP, nên mạng nào chặn cổng này thì không thể khắc phục từ phía ứng dụng khách",
  "The Cloudflare edge refused this connection.": "Mạng biên Cloudflare đã từ chối kết nối này.",
  "Cloudflare's edge refused to register the tunnel connection":
    "Mạng biên của Cloudflare từ chối đăng ký kết nối của đường hầm",
  "A duplicate connection is retried automatically. Otherwise the tunnel's token has most likely expired: start nport again":
    "Kết nối trùng lặp sẽ được thử lại tự động. Nếu không phải vậy, rất có thể token của đường hầm đã hết hạn: hãy khởi động lại nport",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort không hiểu được phản hồi của mạng biên Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport nhận được một thông điệp từ mạng biên của Cloudflare mà nó không đọc được",
  "**Likely a Cloudflare protocol change.** Upgrade NPort; if that does not help, report it":
    "**Có thể do Cloudflare thay đổi giao thức.** Hãy nâng cấp NPort; nếu không hiệu quả, hãy báo lỗi",
  "The tunnel connection was lost and could not be re-established.":
    "Kết nối đường hầm đã bị mất và không thể thiết lập lại.",
  "All edge connections dropped and reconnection was exhausted":
    "Mọi kết nối tới mạng biên đều bị ngắt và đã hết số lần kết nối lại",
  "Check the network; the CLI exits non-zero": "Hãy kiểm tra mạng; CLI thoát với mã khác 0",
  "Your local server refused or reset the request.":
    "Máy chủ cục bộ của bạn đã từ chối hoặc đặt lại yêu cầu.",
  "The local server refused or reset a proxied request":
    "Máy chủ cục bộ đã từ chối hoặc đặt lại một yêu cầu được chuyển tiếp",
  "The tunnel is fine; the local app is not": "Đường hầm vẫn ổn; ứng dụng cục bộ thì không",
  "Shutdown took longer than expected.": "Quá trình tắt mất nhiều thời gian hơn dự kiến.",
  "Graceful shutdown exceeded its deadline": "Quá trình tắt có kiểm soát đã vượt quá thời hạn",
  "Informational; the lease still expires server-side":
    "Chỉ mang tính thông báo; thời hạn vẫn kết thúc ở phía máy chủ",
  "The local port to expose": "Cổng cục bộ cần đưa ra internet",
  "The host to forward to: an IP or a name on your network. Defaults to this machine":
    "Máy đích để chuyển tiếp tới: một IP hoặc một tên trong mạng của bạn. Mặc định là máy này",
  "The subdomain to claim. Omit to have one generated":
    "Tên miền con cần nhận. Bỏ trống để hệ thống tự tạo",
  "The control plane to use. For a self-hosted deployment instead of the public one":
    "Trung tâm điều khiển cần dùng. Dành cho hệ thống tự triển khai thay vì hệ thống công khai",
  "The node directory to discover through. Ignored when `--backend` is given":
    "Danh bạ node dùng để phát hiện. Bị bỏ qua khi có `--backend`",
  "Pin a specific node by id, instead of letting nport choose":
    "Cố định một node cụ thể theo id, thay vì để nport tự chọn",
  "Interface language: `en`, `es`, `vibe` (playful Vietnamese, the default on a Vietnamese locale), or `vi` (plain Vietnamese). Detected from the environment when omitted":
    "Ngôn ngữ giao diện: `en`, `es`, `vibe` (tiếng Việt vui nhộn, mặc định với locale tiếng Việt), hoặc `vi` (tiếng Việt thuần). Tự phát hiện từ môi trường khi bỏ trống",
  "Print the tunnel's URL and nothing else. For scripts":
    "Chỉ in địa chỉ của đường hầm, không in gì khác. Dành cho script",
  "Update nport to the newest release. A Homebrew, apt, winget or npm install is told its own command":
    "Cập nhật nport lên bản phát hành mới nhất. Bản cài qua Homebrew, apt, winget hoặc npm sẽ được chỉ lệnh cập nhật riêng của nó",
  "Print version": "In phiên bản",
  "Print help": "In trợ giúp",
}
