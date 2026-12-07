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
        E::CapacityExhausted => {
            "NPort has no free tunnel slots right now. Try again in a few minutes."
        }
        E::ChallengeExpired => "The security check took too long. Try again.",
        E::ClientTooOld => "This version of NPort is too old for the server. Update the app.",
        E::ConcurrencyLimit => {
            "You already have the most tunnels allowed. Stop one, then try again."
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
            "You have created too many tunnels this hour. Wait a while, then try again."
        }
        E::DnsConflict => "That name already points somewhere else. Choose another name.",
        E::EdgeConnectFailed => {
            "Could not reach Cloudflare's network. Check your internet connection, or a firewall blocking UDP port 7844."
        }
        E::EdgeDiscoveryFailed => {
            "Could not find Cloudflare's network. Check your internet connection and DNS."
        }
        E::EdgeProtocolError => {
            "Cloudflare's network answered in a way the app did not expect. Try again; if it keeps happening, update the app."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare refused this tunnel's connection. Start a new tunnel."
        }
        E::Internal => "Something went wrong on the NPort server. Try again in a moment.",
        E::InvalidOwnerToken => {
            "The server did not recognise this tunnel's owner key. Start a new tunnel."
        }
        E::InvalidRequest => {
            "The server rejected the app's request. Update the app; if that does not help, report it."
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
        E::NodeUnreachable => "The NPort node did not answer. Try again, or choose another node.",
        E::NoNodeAvailable => "No NPort node is available right now. Try again shortly.",
        E::PowInvalid => {
            "The server rejected the app's security check. Try again; if it keeps happening, update the app."
        }
        E::PowRequired => {
            "The server asked for a security check the app did not send. Update the app."
        }
        E::ProvisionFailed => "The tunnel could not be created. Try again in a moment.",
        E::RateLimited => "Too many requests. Wait a moment, then try again.",
        E::RegistrationRefused => "The node directory refused to list this node.",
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
        E::BackendInvalid => "Địa chỉ máy chủ trong Cài đặt không phải URL http(s) hợp lệ.",
        E::CapacityExhausted => "NPort hiện đã hết chỗ cho tunnel mới. Hãy thử lại sau vài phút.",
        E::ChallengeExpired => "Bước kiểm tra bảo mật mất quá nhiều thời gian. Hãy thử lại.",
        E::ClientTooOld => "Phiên bản NPort này đã quá cũ so với máy chủ. Hãy cập nhật ứng dụng.",
        E::ConcurrencyLimit => "Bạn đã mở số tunnel tối đa. Hãy dừng bớt một tunnel rồi thử lại.",
        E::ConfigUnreadable => {
            "Không đọc được tệp cài đặt (~/.nport/config.toml). Hãy kiểm tra tệp có đúng định dạng TOML không."
        }
        E::ConfigUnwritable => {
            "Không lưu được cài đặt vào ~/.nport/config.toml. Hãy kiểm tra quyền ghi của thư mục."
        }
        E::UpdateFailed => "NPort không tự cập nhật được. Bản đang cài vẫn giữ nguyên.",
        E::CreateQuotaExceeded => {
            "Bạn đã tạo quá nhiều tunnel trong giờ này. Hãy đợi một lúc rồi thử lại."
        }
        E::DnsConflict => "Tên này đã trỏ tới nơi khác. Hãy chọn tên khác.",
        E::EdgeConnectFailed => {
            "Không kết nối được tới mạng Cloudflare. Hãy kiểm tra kết nối internet, hoặc tường lửa đang chặn cổng UDP 7844."
        }
        E::EdgeDiscoveryFailed => {
            "Không tìm thấy mạng Cloudflare. Hãy kiểm tra kết nối internet và DNS."
        }
        E::EdgeProtocolError => {
            "Mạng Cloudflare phản hồi theo cách ứng dụng không lường trước. Hãy thử lại; nếu vẫn lỗi, hãy cập nhật ứng dụng."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare từ chối kết nối của tunnel này. Hãy tạo tunnel mới."
        }
        E::Internal => "Máy chủ NPort gặp sự cố. Hãy thử lại sau giây lát.",
        E::InvalidOwnerToken => {
            "Máy chủ không nhận ra khoá chủ sở hữu của tunnel này. Hãy tạo tunnel mới."
        }
        E::InvalidRequest => {
            "Máy chủ từ chối yêu cầu của ứng dụng. Hãy cập nhật ứng dụng; nếu vẫn lỗi, hãy báo lại cho chúng tôi."
        }
        E::InvalidSubdomain => {
            "Tên miền phụ này không hợp lệ. Chỉ dùng chữ thường, chữ số và dấu gạch ngang."
        }
        E::LeaseExpired => "Tunnel này đã hết thời gian. Hãy tạo tunnel mới.",
        E::LocalPortClosed => {
            "Không có gì đang chạy ở cổng này. Hãy khởi động server local rồi thử lại."
        }
        E::LocalPortInvalid => "Cổng này không dùng được. Hãy nhập một số từ 1 đến 65535.",
        E::LocalRequestFailed => "Server local của bạn không trả lời yêu cầu.",
        E::NodeUnreachable => "Node NPort không phản hồi. Hãy thử lại hoặc chọn node khác.",
        E::NoNodeAvailable => "Hiện không có node NPort nào sẵn sàng. Hãy thử lại sau ít phút.",
        E::PowInvalid => {
            "Máy chủ từ chối bước kiểm tra bảo mật của ứng dụng. Hãy thử lại; nếu vẫn lỗi, hãy cập nhật ứng dụng."
        }
        E::PowRequired => {
            "Máy chủ yêu cầu bước kiểm tra bảo mật mà ứng dụng chưa gửi. Hãy cập nhật ứng dụng."
        }
        E::ProvisionFailed => "Không tạo được tunnel. Hãy thử lại sau giây lát.",
        E::RateLimited => "Quá nhiều yêu cầu. Hãy đợi một chút rồi thử lại.",
        E::RegistrationRefused => "Danh bạ node từ chối đưa node này vào danh sách.",
        E::ShutdownTimeout => "Một số yêu cầu vẫn đang chạy khi tunnel dừng.",
        E::SubdomainInUse => {
            "Tên này đã có người dùng. Hãy chọn tên khác, hoặc để trống để tự tạo tên."
        }
        E::SubdomainReserved => "Tên này đã được giữ trước. Hãy chọn tên khác.",
        E::TunnelLost => "Mất kết nối tới tunnel này.",
        E::TunnelNotFound => "Tunnel này không còn tồn tại.",
        E::UpstreamCloudflareError => {
            "Cloudflare báo lỗi khi thiết lập tunnel. Hãy thử lại sau giây lát."
        }
        _ => GENERIC[1],
    }
}

fn es(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "La dirección del servidor en Ajustes no es una URL http(s) válida.",
        E::CapacityExhausted => {
            "NPort no tiene túneles libres ahora mismo. Inténtalo de nuevo en unos minutos."
        }
        E::ChallengeExpired => "La comprobación de seguridad tardó demasiado. Inténtalo de nuevo.",
        E::ClientTooOld => {
            "Esta versión de NPort es demasiado antigua para el servidor. Actualiza la aplicación."
        }
        E::ConcurrencyLimit => {
            "Ya tienes abiertos todos los túneles permitidos. Detén uno y vuelve a intentarlo."
        }
        E::ConfigUnreadable => {
            "No se pudo leer el archivo de ajustes (~/.nport/config.toml). Comprueba que sea TOML válido."
        }
        E::ConfigUnwritable => {
            "No se pudieron guardar los ajustes en ~/.nport/config.toml. Comprueba los permisos de la carpeta."
        }
        E::UpdateFailed => "NPort no pudo actualizarse. La copia instalada no cambió.",
        E::CreateQuotaExceeded => {
            "Has creado demasiados túneles en esta hora. Espera un poco y vuelve a intentarlo."
        }
        E::DnsConflict => "Ese nombre ya apunta a otro sitio. Elige otro nombre.",
        E::EdgeConnectFailed => {
            "No se pudo conectar con la red de Cloudflare. Revisa tu conexión a internet, o un cortafuegos que bloquee el puerto UDP 7844."
        }
        E::EdgeDiscoveryFailed => {
            "No se encontró la red de Cloudflare. Revisa tu conexión a internet y el DNS."
        }
        E::EdgeProtocolError => {
            "La red de Cloudflare respondió de forma inesperada. Inténtalo de nuevo; si sigue pasando, actualiza la aplicación."
        }
        E::EdgeRegistrationRefused => {
            "Cloudflare rechazó la conexión de este túnel. Crea un túnel nuevo."
        }
        E::Internal => "Algo falló en el servidor de NPort. Inténtalo de nuevo en un momento.",
        E::InvalidOwnerToken => {
            "El servidor no reconoció la clave de propietario de este túnel. Crea un túnel nuevo."
        }
        E::InvalidRequest => {
            "El servidor rechazó la solicitud de la aplicación. Actualízala; si no se arregla, avísanos."
        }
        E::InvalidSubdomain => {
            "Ese nombre no es un subdominio válido. Usa minúsculas, números y guiones."
        }
        E::LeaseExpired => "El tiempo de este túnel se agotó. Crea uno nuevo.",
        E::LocalPortClosed => {
            "No hay nada escuchando en ese puerto. Inicia tu servidor local y vuelve a intentarlo."
        }
        E::LocalPortInvalid => "Ese puerto no se puede usar. Escribe un número del 1 al 65535.",
        E::LocalRequestFailed => "Tu servidor local no respondió a la solicitud.",
        E::NodeUnreachable => {
            "El nodo de NPort no respondió. Inténtalo de nuevo o elige otro nodo."
        }
        E::NoNodeAvailable => {
            "No hay ningún nodo de NPort disponible ahora. Inténtalo de nuevo en breve."
        }
        E::PowInvalid => {
            "El servidor rechazó la comprobación de seguridad de la aplicación. Inténtalo de nuevo; si sigue pasando, actualiza la aplicación."
        }
        E::PowRequired => {
            "El servidor pidió una comprobación de seguridad que la aplicación no envió. Actualiza la aplicación."
        }
        E::ProvisionFailed => "No se pudo crear el túnel. Inténtalo de nuevo en un momento.",
        E::RateLimited => "Demasiadas solicitudes. Espera un momento y vuelve a intentarlo.",
        E::RegistrationRefused => "El directorio de nodos se negó a listar este nodo.",
        E::ShutdownTimeout => "Algunas solicitudes seguían en curso cuando el túnel se detuvo.",
        E::SubdomainInUse => {
            "Ese nombre ya está en uso. Elige otro o déjalo vacío para generar uno."
        }
        E::SubdomainReserved => "Ese nombre está reservado. Elige otro.",
        E::TunnelLost => "Se perdió la conexión con este túnel.",
        E::TunnelNotFound => "Ese túnel ya no existe.",
        E::UpstreamCloudflareError => {
            "Cloudflare devolvió un error al configurar el túnel. Inténtalo de nuevo en un momento."
        }
        _ => GENERIC[2],
    }
}

/// The same facts as [`vi`], in the launch-day voice. Screens are named as the vibe catalogue names
/// them (`Chỉnh chọt`, not `Cài đặt`), because that is what this reader sees in the sidebar.
fn vibe(code: ErrorCode) -> &'static str {
    use ErrorCode as E;
    match code {
        E::BackendInvalid => "Địa chỉ server trong Chỉnh chọt hông phải URL http(s) xịn.",
        E::CapacityExhausted => {
            "NPort đang đông như hội, hết suất đào hầm rồi. Vài phút nữa quay lại nha."
        }
        E::ChallengeExpired => "Khâu kiểm tra bảo mật chậm quá trời. Thử lại phát nữa nha.",
        E::ClientTooOld => "Bản NPort này cổ lỗ sĩ quá, server chê rồi. Lên đời app đi nè.",
        E::ConcurrencyLimit => {
            "Bạn mở đủ số hầm tối đa rồi, tham quá à. Tắt bớt một cái rồi thử lại."
        }
        E::ConfigUnreadable => {
            "Đọc file cài đặt (~/.nport/config.toml) hông được. Coi lại file có đúng chuẩn TOML không nha."
        }
        E::ConfigUnwritable => {
            "Lưu cài đặt vô ~/.nport/config.toml hông được. Coi lại quyền ghi của thư mục nha."
        }
        E::UpdateFailed => "Lên đời thất bại. Bản đang cài vẫn y nguyên, đừng lo.",
        E::CreateQuotaExceeded => {
            "Giờ này bạn đào hầm hơi bị nhiều rồi. Nghỉ xíu rồi quay lại nha."
        }
        E::DnsConflict => "Tên này đang trỏ chỗ khác rồi. Chọn tên khác nha.",
        E::EdgeConnectFailed => {
            "Với hoài không tới mạng Cloudflare. Coi lại internet, hoặc tường lửa đang chặn cổng UDP 7844."
        }
        E::EdgeDiscoveryFailed => {
            "Lạc trôi, tìm hông ra mạng Cloudflare. Coi lại internet với DNS nha."
        }
        E::EdgeProtocolError => {
            "Cloudflare trả lời kiểu gì app nghe hông hiểu. Thử lại phát nữa; vẫn vậy thì lên đời app nha."
        }
        E::EdgeRegistrationRefused => "Cloudflare không cho hầm này vô cửa. Đào hầm mới đi nha.",
        E::Internal => "Server NPort đang dỗi. Đợi xíu rồi thử lại nha.",
        E::InvalidOwnerToken => {
            "Server không nhận ra chìa khoá chủ của hầm này. Đào hầm mới đi nha."
        }
        E::InvalidRequest => {
            "Server không chịu request của app. Lên đời app đi; vẫn vậy thì báo bug giùm tụi mình."
        }
        E::InvalidSubdomain => {
            "Subdomain này sai luật rồi. Chỉ xài chữ thường, số với dấu gạch ngang thôi."
        }
        E::LeaseExpired => "Hầm này hết giờ quẩy rồi. Đào hầm mới đi nha.",
        E::LocalPortClosed => {
            "Port này vắng tanh, chưa ai chạy server hết. Bật server local lên rồi thử lại nha."
        }
        E::LocalPortInvalid => "Port này hông xài được. Nhập số từ 1 tới 65535 nha.",
        E::LocalRequestFailed => "Server local của bạn vừa phũ một request.",
        E::NodeUnreachable => "Trạm NPort gọi hoài không bắt máy. Thử lại hoặc chọn trạm khác nha.",
        E::NoNodeAvailable => "Giờ không có trạm NPort nào rảnh. Vài phút nữa thử lại nha.",
        E::PowInvalid => {
            "Server chê bài kiểm tra bảo mật của app. Thử lại phát nữa; vẫn vậy thì lên đời app nha."
        }
        E::PowRequired => "Server đòi bài kiểm tra bảo mật mà app chưa nộp. Lên đời app đi nha.",
        E::ProvisionFailed => "Đào hầm không nổi, toang. Đợi xíu rồi thử lại nha.",
        E::RateLimited => "Spam dữ quá rồi. Hít thở sâu, đợi chút rồi thử lại.",
        E::RegistrationRefused => "Danh bạ trạm không chịu ghi tên trạm này vô.",
        E::ShutdownTimeout => "Hầm tắt rồi mà vẫn còn vài request chạy dở.",
        E::SubdomainInUse => {
            "Tên này có chủ rồi bạn ơi. Chọn tên khác, hoặc để trống cho máy đặt giùm."
        }
        E::SubdomainReserved => "Tên này có người đặt gạch rồi. Chọn tên khác nha.",
        E::TunnelLost => "Toang, đứt kết nối với hầm này rồi.",
        E::TunnelNotFound => "Hầm này bay màu rồi, hết còn.",
        E::UpstreamCloudflareError => "Cloudflare báo lỗi lúc dựng hầm. Đợi xíu rồi thử lại nha.",
        _ => GENERIC[3],
    }
}

#[cfg(test)]
#[path = "errors_tests.rs"]
mod tests;
