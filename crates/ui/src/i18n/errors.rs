//! What each error code means to the person looking at the window, in their language.
//!
//! The old app showed the registry code alone (`LOCAL_PORT_CLOSED`), and the owner overruled that
//! (D18 in `docs/DESKTOP_PORT.md`): a code tells a support thread what happened and tells a user
//! nothing. So the window says this sentence and keeps the code beneath it, small, for the report.
//!
//! **Written for the window, not copied from `apps/cli`.** The CLI's sentences name flags (`omit
//! -s`) and its files; these name screens and buttons. Every code gets one, server-side ones too —
//! the desktop has no `UNTRANSLATED` list, because whatever reaches this window reaches a person.

use nport_contract::ErrorCode;

use super::Lang;

/// The sentence for `code` in `lang`. [`ErrorCode`] is `#[non_exhaustive]`, so a code added to the
/// contract lands on the generic fallback until it is written here — and a test fails until it is.
#[must_use]
pub fn describe(lang: Lang, code: ErrorCode) -> &'static str {
    match lang {
        Lang::En => en(code),
        Lang::Vi => vi(code),
        Lang::Es => es(code),
        Lang::Vibe => vibe(code),
    }
}

/// The fallback: true of any code, and specific about none of them.
pub(crate) const GENERIC: [&str; 4] = [
    "Something went wrong.",
    "Đã xảy ra lỗi.",
    "Algo salió mal.",
    "Toang rồi, có gì đó trục trặc.",
];

fn en(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "The server address in Settings is not a valid http(s) URL.",
        E::CapacityExhausted => "This NPort server is full right now. Try again in a few minutes.",
        E::ChallengeExpired => "The security check took too long. Try again.",
        E::ClientTooOld => "This version of NPort is too old for the server. Update the app.",
        E::ConcurrencyLimit => {
            "You have as many tunnels open as you are allowed. Stop one, then try again."
        }
        E::ConfigUnreadable => {
            "Your settings file (~/.nport/config.toml) could not be read. Check that it is valid TOML."
        }
        E::ConfigUnwritable => {
            "Settings could not be saved to ~/.nport/config.toml. Check the folder's permissions."
        }
        // The CLI's `--update` (ADR-0101); the desktop app never raises it, but every code has a sentence.
        E::UpdateFailed => "NPort could not update itself. The installed copy is unchanged.",
        E::CreateQuotaExceeded => {
            "You created too many tunnels in the last hour. Wait a while, then try again."
        }
        E::DnsConflict => "That name already points somewhere else. Choose another name.",
        E::EdgeConnectFailed => {
            "Could not reach Cloudflare's network. Check your internet connection, and whether a firewall blocks UDP port 7844."
        }
        E::EdgeDiscoveryFailed => {
            "Could not find Cloudflare's network. Check your internet connection and DNS."
        }
        E::EdgeProtocolError => {
            "Cloudflare's network sent a reply the app did not expect. Try again. If it keeps happening, update the app."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare refused this tunnel's connection. Start a new tunnel."
        }
        E::Internal => "Something went wrong on the NPort server. Try again in a moment.",
        E::InvalidOwnerToken => {
            "The server did not recognise this tunnel's owner token. Start a new tunnel."
        }
        E::InvalidRequest => {
            "The server rejected the app's request. Update the app, and report it if that does not help."
        }
        E::InvalidSubdomain => {
            "That name is not a valid subdomain. Use lowercase letters, digits and hyphens."
        }
        E::LeaseExpired => "This tunnel's time is up. Start a new one.",
        E::LocalPortClosed => {
            "Nothing is running on that port. Start your local server, then try again."
        }
        E::LocalPortInvalid => "That port cannot be used. Enter a number from 1 to 65535.",
        E::LocalRequestFailed => "Your local server did not answer the request.",
        E::NodeUnreachable => {
            "The NPort server did not answer. Try again, or choose another server."
        }
        E::NoNodeAvailable => "No NPort server is available right now. Try again shortly.",
        E::PowInvalid => {
            "The server rejected the app's security check. Try again. If it keeps happening, update the app."
        }
        E::PowRequired => {
            "The server asked for a security check the app did not send. Update the app."
        }
        E::ProvisionFailed => "The tunnel could not be created. Try again in a moment.",
        E::RateLimited => "Too many requests. Wait a moment, then try again.",
        E::RegistrationRefused => "The server list refused to add this server.",
        E::ShutdownTimeout => "Some requests were still running when the tunnel stopped.",
        E::SubdomainInUse => {
            "That name is taken. Choose another, or leave it empty to get a generated one."
        }
        E::SubdomainReserved => "That name is reserved. Choose another.",
        E::TunnelLost => "The connection to this tunnel was lost.",
        E::TunnelNotFound => "That tunnel no longer exists.",
        E::UpstreamCloudflareError => {
            "Cloudflare returned an error while setting up the tunnel. Try again in a moment."
        }
        _ => GENERIC[0],
    }
}

fn vi(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "Địa chỉ server trong Cài đặt không phải URL http(s) hợp lệ.",
        E::CapacityExhausted => "Server NPort này đang hết chỗ. Vài phút nữa thử lại.",
        E::ChallengeExpired => "Bước kiểm tra bảo mật chạy quá lâu. Thử lại lần nữa.",
        E::ClientTooOld => "Bản NPort này quá cũ, server không nhận nữa. Cập nhật app rồi thử lại.",
        E::ConcurrencyLimit => "Bạn đang mở đủ số tunnel được phép. Dừng một tunnel rồi thử lại.",
        E::ConfigUnreadable => {
            "Không đọc được file cài đặt (~/.nport/config.toml). Kiểm tra xem file có đúng TOML không."
        }
        E::ConfigUnwritable => {
            "Không lưu được cài đặt vào ~/.nport/config.toml. Kiểm tra quyền ghi của thư mục."
        }
        E::UpdateFailed => "NPort không tự cập nhật được. Bản đang cài vẫn giữ nguyên.",
        E::CreateQuotaExceeded => {
            "Bạn đã tạo quá nhiều tunnel trong một giờ qua. Đợi một lúc rồi thử lại."
        }
        E::DnsConflict => "Tên này đã trỏ tới chỗ khác. Chọn tên khác.",
        E::EdgeConnectFailed => {
            "Không kết nối được tới mạng Cloudflare. Kiểm tra internet, và xem tường lửa có chặn port UDP 7844 không."
        }
        E::EdgeDiscoveryFailed => "Không tìm thấy mạng Cloudflare. Kiểm tra internet và DNS.",
        E::EdgeProtocolError => {
            "Mạng Cloudflare trả về thứ app không hiểu. Thử lại. Nếu vẫn bị, cập nhật app."
        }
        E::EdgeRegistrationRefused => "Cloudflare từ chối kết nối của tunnel này. Mở tunnel mới.",
        E::Internal => "Server NPort gặp sự cố. Thử lại sau ít giây.",
        E::InvalidOwnerToken => "Server không nhận ra owner token của tunnel này. Mở tunnel mới.",
        E::InvalidRequest => {
            "Server từ chối request của app. Cập nhật app. Nếu vẫn lỗi, báo lại cho chúng tôi."
        }
        E::InvalidSubdomain => {
            "Tên này không phải subdomain hợp lệ. Chỉ dùng chữ thường, số và dấu gạch ngang."
        }
        E::LeaseExpired => "Tunnel này đã hết giờ. Mở tunnel mới.",
        E::LocalPortClosed => "Không có gì đang chạy ở port này. Bật server local lên rồi thử lại.",
        E::LocalPortInvalid => "Port này không dùng được. Nhập một số từ 1 đến 65535.",
        E::LocalRequestFailed => "Server local của bạn không trả lời request.",
        E::NodeUnreachable => "Server NPort không trả lời. Thử lại, hoặc chọn server khác.",
        E::NoNodeAvailable => "Hiện không có server NPort nào nhận tunnel. Thử lại sau ít phút.",
        E::PowInvalid => {
            "Server từ chối bước kiểm tra bảo mật của app. Thử lại. Nếu vẫn bị, cập nhật app."
        }
        E::PowRequired => "Server cần một bước kiểm tra bảo mật mà app không gửi. Cập nhật app.",
        E::ProvisionFailed => "Không tạo được tunnel. Thử lại sau ít giây.",
        E::RateLimited => "Quá nhiều request. Đợi một chút rồi thử lại.",
        E::RegistrationRefused => "Danh sách server từ chối thêm server này.",
        E::ShutdownTimeout => "Tunnel dừng khi vẫn còn vài request đang chạy.",
        E::SubdomainInUse => {
            "Tên này đã có người dùng. Chọn tên khác, hoặc để trống để tự tạo tên."
        }
        E::SubdomainReserved => "Tên này đã được giữ trước. Chọn tên khác.",
        E::TunnelLost => "Mất kết nối tới tunnel này.",
        E::TunnelNotFound => "Tunnel này không còn nữa.",
        E::UpstreamCloudflareError => "Cloudflare báo lỗi khi tạo tunnel. Thử lại sau ít giây.",
        _ => GENERIC[1],
    }
}

fn es(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "La dirección del server en Ajustes no es una URL http(s) válida.",
        E::CapacityExhausted => {
            "Este server de NPort está lleno ahora mismo. Inténtalo de nuevo en unos minutos."
        }
        E::ChallengeExpired => "La comprobación de seguridad tardó demasiado. Inténtalo de nuevo.",
        E::ClientTooOld => {
            "Esta versión de NPort es demasiado antigua para el server. Actualiza la app."
        }
        E::ConcurrencyLimit => {
            "Ya tienes abiertos todos los tunnels permitidos. Cierra uno y vuelve a intentarlo."
        }
        E::ConfigUnreadable => {
            "No se pudo leer el archivo de ajustes (~/.nport/config.toml). Comprueba que sea TOML válido."
        }
        E::ConfigUnwritable => {
            "No se pudieron guardar los ajustes en ~/.nport/config.toml. Comprueba los permisos de la carpeta."
        }
        E::UpdateFailed => "NPort no pudo actualizarse. La copia instalada no cambió.",
        E::CreateQuotaExceeded => {
            "Has creado demasiados tunnels en la última hora. Espera un poco y vuelve a intentarlo."
        }
        E::DnsConflict => "Ese nombre ya apunta a otro sitio. Elige otro nombre.",
        E::EdgeConnectFailed => {
            "No se pudo conectar con la red de Cloudflare. Revisa tu conexión a internet y si un cortafuegos bloquea el port UDP 7844."
        }
        E::EdgeDiscoveryFailed => {
            "No se encontró la red de Cloudflare. Revisa tu conexión a internet y el DNS."
        }
        E::EdgeProtocolError => {
            "La red de Cloudflare respondió algo que la app no esperaba. Inténtalo de nuevo. Si sigue pasando, actualiza la app."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare rechazó la conexión de este tunnel. Crea un tunnel nuevo."
        }
        E::Internal => "Algo falló en el server de NPort. Inténtalo de nuevo en un momento.",
        E::InvalidOwnerToken => {
            "El server no reconoció el owner token de este tunnel. Crea un tunnel nuevo."
        }
        E::InvalidRequest => {
            "El server rechazó el request de la app. Actualízala y, si sigue fallando, avísanos."
        }
        E::InvalidSubdomain => {
            "Ese nombre no es un subdomain válido. Usa minúsculas, números y guiones."
        }
        E::LeaseExpired => "El tiempo de este tunnel se agotó. Crea uno nuevo.",
        E::LocalPortClosed => {
            "No hay nada escuchando en ese port. Inicia tu server local y vuelve a intentarlo."
        }
        E::LocalPortInvalid => "Ese port no se puede usar. Escribe un número del 1 al 65535.",
        E::LocalRequestFailed => "Tu server local no respondió al request.",
        E::NodeUnreachable => {
            "El server de NPort no respondió. Inténtalo de nuevo o elige otro server."
        }
        E::NoNodeAvailable => {
            "No hay ningún server de NPort disponible ahora. Inténtalo de nuevo en breve."
        }
        E::PowInvalid => {
            "El server rechazó la comprobación de seguridad de la app. Inténtalo de nuevo. Si sigue pasando, actualiza la app."
        }
        E::PowRequired => {
            "El server pidió una comprobación de seguridad que la app no envió. Actualiza la app."
        }
        E::ProvisionFailed => "No se pudo crear el tunnel. Inténtalo de nuevo en un momento.",
        E::RateLimited => "Demasiados requests. Espera un momento y vuelve a intentarlo.",
        E::RegistrationRefused => "La lista de servers se negó a añadir este server.",
        E::ShutdownTimeout => "Algunos requests seguían en curso cuando el tunnel se detuvo.",
        E::SubdomainInUse => {
            "Ese nombre ya está en uso. Elige otro o déjalo vacío para generar uno."
        }
        E::SubdomainReserved => "Ese nombre está reservado. Elige otro.",
        E::TunnelLost => "Se perdió la conexión con este tunnel.",
        E::TunnelNotFound => "Ese tunnel ya no existe.",
        E::UpstreamCloudflareError => {
            "Cloudflare devolvió un error al configurar el tunnel. Inténtalo de nuevo en un momento."
        }
        _ => GENERIC[2],
    }
}

/// The same facts as [`vi`], in the launch-day voice, with the slang where it lands (ADR-0105). Screens are named as the vibe catalogue names
/// them (`Chỉnh chọt`, not `Cài đặt`), because that is what this reader sees in the sidebar.
fn vibe(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "Địa chỉ server trong Chỉnh chọt không phải URL http(s) hợp lệ nha.",
        E::CapacityExhausted => "Server NPort này full chỗ rồi. Vài phút nữa quay lại nha.",
        E::ChallengeExpired => "Khâu kiểm tra bảo mật lâu quá. Thử lại phát nữa nha.",
        E::ClientTooOld => "Bản NPort này cũ quá, server không chịu. Cập nhật app đi nè.",
        E::ConcurrencyLimit => "Bạn mở đủ số tunnel cho phép rồi. Tắt bớt một cái rồi thử lại nha.",
        E::ConfigUnreadable => {
            "Không đọc được file cài đặt (~/.nport/config.toml). Coi lại file có đúng TOML không nha."
        }
        E::ConfigUnwritable => {
            "Không lưu được vô ~/.nport/config.toml. Coi lại quyền ghi của thư mục nha."
        }
        E::UpdateFailed => "Cập nhật không được. Bản đang cài vẫn y nguyên, đừng lo.",
        E::CreateQuotaExceeded => {
            "Một giờ qua bạn mở hơi bị nhiều tunnel rồi. Nghỉ xíu rồi quay lại nha."
        }
        E::DnsConflict => "Tên này đang trỏ chỗ khác rồi. Chọn tên khác nha.",
        E::EdgeConnectFailed => {
            "Không với tới mạng Cloudflare. Coi lại internet, với tường lửa có chặn port UDP 7844 không."
        }
        E::EdgeDiscoveryFailed => {
            "Tìm hoài không ra mạng Cloudflare. Coi lại internet với DNS nha."
        }
        E::EdgeProtocolError => {
            "Cloudflare trả lời gì đó app không hiểu. Thử lại phát nữa, vẫn vậy thì cập nhật app nha."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare không cho tunnel này kết nối. Mở tunnel mới đi nha."
        }
        E::Internal => "Server NPort đang trục trặc. Đợi xíu rồi thử lại nha.",
        E::InvalidOwnerToken => {
            "Server không nhận ra owner token của tunnel này. Mở tunnel mới đi nha."
        }
        E::InvalidRequest => {
            "Server không chịu request của app. Cập nhật app thử, vẫn vậy thì báo bug giùm tụi mình nha."
        }
        E::InvalidSubdomain => {
            "Subdomain này sai luật rồi. Chỉ xài chữ thường, số với dấu gạch ngang thôi."
        }
        E::LeaseExpired => "Tunnel này hết giờ rồi. Mở tunnel mới đi nha.",
        E::LocalPortClosed => "Port này chưa có gì chạy hết. Bật server local lên rồi thử lại nha.",
        E::LocalPortInvalid => "Port này không xài được. Nhập số từ 1 tới 65535 nha.",
        E::LocalRequestFailed => "Server local của bạn bơ request này luôn.",
        E::NodeUnreachable => {
            "Gọi server NPort mà không ai bắt máy. Thử lại hoặc chọn server khác nha."
        }
        E::NoNodeAvailable => "Giờ không có server NPort nào rảnh. Vài phút nữa thử lại nha.",
        E::PowInvalid => {
            "Server không chịu bài kiểm tra bảo mật của app. Thử lại phát nữa, vẫn vậy thì cập nhật app nha."
        }
        E::PowRequired => "Server đòi bài kiểm tra bảo mật mà app chưa nộp. Cập nhật app đi nha.",
        E::ProvisionFailed => "Tạo tunnel không được. Đợi xíu rồi thử lại nha.",
        E::RateLimited => "Gửi request nhanh quá rồi. Đợi chút rồi thử lại.",
        E::RegistrationRefused => "Danh sách server không chịu ghi tên server này vô.",
        E::ShutdownTimeout => "Tunnel tắt rồi mà vẫn còn vài request chạy dở.",
        E::SubdomainInUse => "Tên này có chủ rồi. Chọn tên khác, hoặc để trống cho tự đặt.",
        E::SubdomainReserved => "Tên này có người đặt gạch rồi. Chọn tên khác nha.",
        E::TunnelLost => "Đứt kết nối với tunnel này rồi.",
        E::TunnelNotFound => "Tunnel này bay màu rồi.",
        E::UpstreamCloudflareError => {
            "Cloudflare báo lỗi lúc dựng tunnel. Đợi xíu rồi thử lại nha."
        }
        _ => GENERIC[3],
    }
}

#[cfg(test)]
#[path = "errors_tests.rs"]
mod tests;
