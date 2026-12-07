<p align="center">
  <a href="https://nport.link">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="apps/web/public/nport-logo-dark.png">
      <img src="apps/web/public/nport-logo-light.png" alt="Logo NPort" width="96" height="96">
    </picture>
  </a>
</p>

<h1 align="center">NPort</h1>

<p align="center">
  Đưa localhost lên internet bằng một lệnh.<br>
  Port trên máy bạn có ngay một URL HTTPS công khai, chạy qua mạng của Cloudflare. Không cần tài khoản.
</p>

<p align="center">
  <a href="https://www.npmjs.com/package/nport"><img src="https://img.shields.io/npm/v/nport?color=cb3837&logo=npm" alt="Phiên bản npm"></a>
  <a href="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml"><img src="https://github.com/tuanngocptn/nport/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/tuanngocptn/nport/stargazers"><img src="https://img.shields.io/github/stars/tuanngocptn/nport?style=flat&logo=github" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0%20%2B%20Commons%20Clause-lightgrey" alt="License"></a>
</p>

<p align="center">
  <a href="https://nport.link/vi">Website</a> ·
  <a href="#cài-đặt">Cài đặt</a> ·
  <a href="#cách-dùng">Cách dùng</a> ·
  <a href="apps/web/src/content/docs/vi">Tài liệu</a> ·
  <a href="#đóng-góp">Đóng góp</a>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Tiếng Việt</b>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/app-dark.png">
    <img src=".github/assets/app-light.png" alt="Ứng dụng desktop NPort đang chạy hai tunnel" width="860">
  </picture>
</p>

```bash
nport 3000 -s myapp
# https://myapp.nport.link  →  localhost:3000
```

## Vì sao dùng NPort

- **Không cần đăng ký.** Không tài khoản, không API key, không dashboard. Cài xong là chạy.
- **Subdomain của riêng bạn.** Chọn `myapp.nport.link` bằng `-s`, hoặc để NPort đặt ngẫu nhiên.
- **Có sẵn HTTPS.** TLS kết thúc ở edge của Cloudflare. WebSocket và Server-Sent Events chạy bình thường.
- **Ba tunnel cùng lúc.** App chính, chỗ nhận webhook và một bản preview, chạy song song.
- **Một file binary.** Viết bằng Rust. Không phải tải thêm gì lúc chạy, không cần cài `cloudflared`.
- **Có app desktop và CLI.** macOS, Windows và Linux, trên chip Apple, Intel và ARM.
- **Dùng được với trợ lý AI.** `nport --mcp` để Claude, Cursor hay bất kỳ MCP client nào tự mở tunnel cho bạn.
- **Tự chạy server riêng.** Deploy backend lên tài khoản Cloudflare và domain của bạn.

Hợp để gửi người khác xem việc đang làm dở, nhận webhook từ Stripe hay GitHub, test trên điện thoại
thật, hoặc demo cho khách mà không phải deploy.

## Cài đặt

> [!NOTE]
> NPort 3.0 (repo này) đang ở giai đoạn test cuối. Trước khi ra bản chính thức, `npm install -g nport`
> vẫn cài bản 2.x, dùng cùng các lệnh. Các cách cài còn lại có từ bản 3.0.

| Nền tảng | Lệnh |
| --- | --- |
| Mọi máy có Node.js | `npm install -g nport` |
| macOS, Linux | `brew install tuanngocptn/tap/nport` |
| Windows | `winget install Tuanngocptn.NPort` |
| Debian, Ubuntu | qua apt repository, xem [hướng dẫn cài](apps/web/src/content/docs/vi/install.mdx#linux) |
| App desktop | một nút bấm trên [nport.link](https://nport.link/vi) |

Mọi bản phát hành đều có trên [GitHub Releases](https://github.com/tuanngocptn/nport/releases), kèm
checksum và build attestation. Cách cập nhật, gỡ và kiểm tra file tải về có trong
[hướng dẫn cài](apps/web/src/content/docs/vi/install.mdx).

## Cách dùng

```bash
nport 3000                      # subdomain ngẫu nhiên
nport 3000 -s myapp             # https://myapp.nport.link
nport 8080 --host 192.168.1.20  # trỏ tới một máy khác trong mạng LAN
nport --update                  # cập nhật binary bạn tự tải về
```

Mỗi tunnel có thời hạn do server đặt, và `nport` hiện thời gian còn lại. Mọi flag có trong
[CLI reference](apps/web/src/content/docs/vi/cli.mdx).

### App desktop

Bật, tắt tunnel, xem từng request lúc nó tới, và mở lại tunnel hôm qua từ lịch sử. Đóng cửa sổ thì
app vẫn nằm trên menu bar.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/inspector-dark.png">
    <img src=".github/assets/inspector-light.png" alt="Màn hình xem request trong app desktop NPort" width="860">
  </picture>
</p>

### Dùng từ trợ lý AI

Trong Claude Code:

```
/plugin install nport --marketplace tuanngocptn/nport
```

Với MCP client khác, thêm đoạn này vào cấu hình:

```json
{ "mcpServers": { "nport": { "command": "nport", "args": ["--mcp"] } } }
```

Rồi cứ nói bình thường: *"share dev server ở port 3000 giúp tôi"*. Chi tiết trong
[hướng dẫn MCP](apps/web/src/content/docs/vi/mcp.mdx).

## Cách hoạt động

```mermaid
flowchart LR
    V(["Người truy cập"]) -->|https://myapp.nport.link| E["Edge của Cloudflare"]
    E -->|tunnel| C["nport trên máy bạn"]
    C --> L(["localhost:3000"])
    C -.->|tạo và dọn tunnel| A["NPort API<br/>(Cloudflare Workers)"]
```

File `nport` nói chuyện trực tiếp bằng giao thức tunnel của Cloudflare. Request đi thẳng từ edge của
Cloudflare về máy bạn. NPort API chỉ tạo tunnel và DNS record, rồi xoá chúng khi bạn dừng. API không
bao giờ thấy dữ liệu đi qua tunnel.

## Trước khi dùng

- **Dùng để phát triển và demo, không dùng cho production.** Tunnel chạy trên tài khoản Cloudflare đã
  tạo ra nó, và người quản lý tài khoản đó có thể đọc được dữ liệu, giống như mọi chỗ hosting không
  phải của bạn. Đừng gửi mật khẩu hay dữ liệu cá nhân qua tunnel.
- **Giao thức tunnel là của Cloudflare và không có tài liệu chính thức.** NPort tự viết lại bằng Rust
  thay vì kèm `cloudflared`. Nếu Cloudflare đổi giao thức, client có thể hỏng cho tới khi có bản sửa.
  Bối cảnh và những rủi ro đã chấp nhận nằm trong [DECISIONS](docs/DECISIONS.md) (ADR-0002 và ADR-0017).

## Website

[nport.link](https://nport.link/vi) có nút tải app, tài liệu cho người dùng và một trang cho mỗi mã lỗi
mà CLI có thể báo. Mã nguồn ở [`apps/web`](apps/web).

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/site-dark.png">
    <img src=".github/assets/site-light.png" alt="Trang chủ nport.link" width="860">
  </picture>
</p>

## Cấu trúc repo

| Thư mục | Là gì | Viết bằng |
| --- | --- | --- |
| [`apps/cli`](apps/cli), [`crates/cli`](crates/cli) | lệnh `nport` | Rust |
| [`apps/desktop`](apps/desktop), [`crates/ui`](crates/ui) | app desktop | Rust, egui |
| [`crates/core`](crates/core), [`crates/protocol`](crates/protocol) | vòng đời tunnel và giao thức connector | Rust, quinn, Cap'n Proto |
| [`apps/gateway`](apps/gateway) | API công khai: giới hạn request, rồi chuyển tiếp | TypeScript, Hono, Workers |
| [`apps/node`](apps/node) | tạo và dọn tunnel | Workers, Durable Objects |
| [`apps/registry`](apps/registry) | danh sách server mà client có thể dùng | Workers |
| [`apps/web`](apps/web) | nport.link | vinext trên Workers |
| [`packages/contract`](packages/contract) | hợp đồng API và mã lỗi | zod, OpenAPI |

## Đóng góp

Cần Node 24 và [rustup](https://rustup.rs). Không cần tài khoản Cloudflare: `pnpm dev` chạy với một
Cloudflare giả lập trong bộ nhớ.

```bash
corepack enable && pnpm install   # cài dependency và git hook
pnpm dev                          # toàn bộ backend trên :8787
pnpm dev:cli                      # terminal thứ hai: mở tunnel localhost:3000 qua backend đó
cargo run -p nport-desktop        # app desktop
```

Trước khi gửi pull request:

```bash
pnpm lint && pnpm typecheck && pnpm test
cargo clippy --all-targets -- -D warnings && cargo test
```

Bắt đầu từ [CONTRIBUTING](docs/CONTRIBUTING.md). Tài liệu cho người đóng góp nằm trong
[`docs/`](docs) và viết bằng tiếng Anh:

| | |
| --- | --- |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | các thành phần, đường đi của request, state, các kiểu lỗi |
| [PROTOCOL](docs/PROTOCOL.md) | định dạng giao thức connector |
| [API](docs/API.md) · [ERRORS](docs/ERRORS.md) | hợp đồng API và danh sách mã lỗi |
| [DECISIONS](docs/DECISIONS.md) | vì sao làm theo cách này |
| [ROADMAP](docs/ROADMAP.md) · [TASKS](docs/TASKS.md) | đã xong gì, tiếp theo làm gì |
| [TESTING](docs/TESTING.md) · [CI](docs/CI.md) | các tầng test và workflow |
| [SELF_HOSTING](docs/SELF_HOSTING.md) · [DEPLOYMENT](docs/DEPLOYMENT.md) | tự chạy server riêng |
| [OPERATIONS](docs/OPERATIONS.md) · [RELEASE](docs/RELEASE.md) | vận hành và phát hành |

## Bảo mật

Đừng mở issue công khai cho lỗ hổng bảo mật. Xem [SECURITY.md](.github/SECURITY.md).

## License

Apache License 2.0 kèm Commons Clause. Bạn được dùng, sửa và chạy NPort thoải mái, nhưng không được
bán nó hay bán dịch vụ dựng trên nó. Xem [LICENSE](LICENSE).

Dựng trên [Cloudflare](https://www.cloudflare.com), [Rust](https://www.rust-lang.org),
[Hono](https://hono.dev), [quinn](https://github.com/quinn-rs/quinn) và
[Cap'n Proto](https://capnproto.org). Phần connector dựa theo
[`cloudflare/cloudflared`](https://github.com/cloudflare/cloudflared) (Apache-2.0).

<p align="center">
  Làm với ❤️ tại Việt Nam bởi <a href="https://github.com/tuanngocptn">Nick Pham</a>.<br>
  Nếu NPort giúp bạn tiết kiệm thời gian, cho một ⭐ nhé, và
  <a href="https://www.buymeacoffee.com/tuanngocptn">một ly cà phê</a> sẽ giúp trả tiền server.
</p>
