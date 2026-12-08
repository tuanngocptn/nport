/** Error-code pages and the CLI reference in Spanish, keyed by the English sentence (ADR-0107). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "El body del request no es válido.",
  "The body is not valid JSON, or does not match the schema":
    "El body no es JSON válido, o no coincide con el schema",
  "Upgrade the client. If an official build sends this, it is a bug":
    "Actualiza el client. Si una build oficial envía esto, es un bug",
  "That subdomain is not allowed.": "Ese subdomain no está permitido.",
  "The name breaks one of the subdomain rules": "El nombre incumple una de las reglas de subdomain",
  "Use 3–63 characters from `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule the name broke":
    "Usa 3–63 caracteres de `a-z`, `0-9` y `-`, empezando y terminando con una letra o un dígito. `details.reason` indica qué regla incumple el nombre",
  "The proof-of-work solution is not valid.": "La solución de proof-of-work no es válida.",
  "The nonce does not solve the challenge, or the challenge's HMAC does not match":
    "El nonce no resuelve el challenge, o el HMAC del challenge no coincide",
  "Fetch a new challenge and solve it again. If this keeps happening, the client has a bug":
    "Pide un challenge nuevo y resuélvelo otra vez. Si sigue pasando, el client tiene un bug",
  "The proof-of-work challenge has expired.": "El challenge de proof-of-work caducó.",
  "The challenge's validity window has passed": "Ya pasó el periodo de validez del challenge",
  "Fetch a new challenge": "Pide un challenge nuevo",
  "That subdomain is reserved.": "Ese subdomain está reservado.",
  "The name is on the reserved list": "El nombre está en la lista de reservados",
  "Choose another name": "Elige otro nombre",
  "That owner token does not match this tunnel.": "Ese owner token no corresponde a este tunnel.",
  "The request had no owner token for this tunnel, or had the wrong one":
    "El request no llevaba el owner token de este tunnel, o llevaba otro",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Solo el client que creó un tunnel puede cambiarlo o cerrarlo. Usa ese client, o espera a que el tunnel caduque",
  "The server list refused to add your server.": "La lista de servers se negó a añadir tu server.",
  "Your server's domain proof is missing or wrong, or the server list could not reach your server's `/v1/meta`":
    "Falta la prueba de domain de tu server o es incorrecta, o la lista de servers no pudo llegar a `/v1/meta` de tu server",
  "Publish the `_nport-node` TXT record that proves you control your server's domain. `docs/SELF_HOSTING.md` in the NPort repository shows how. `details.reason` says which check failed":
    "Publica el TXT record `_nport-node` que demuestra que controlas el domain de tu server. `docs/SELF_HOSTING.md` en el repositorio de NPort explica cómo. `details.reason` indica qué comprobación falló",
  "No tunnel exists for that subdomain.": "No existe ningún tunnel para ese subdomain.",
  "No tunnel with that name exists": "No existe ningún tunnel con ese nombre",
  "Nothing to do. It may have expired already":
    "No tienes que hacer nada. Puede que ya haya caducado",
  "That subdomain is in use.": "Ese subdomain está en uso.",
  "Someone else has a tunnel on that name right now":
    "Otra persona tiene ahora mismo un tunnel con ese nombre",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Elige otro nombre, o espera a que quede libre. `details.expiresAt` indica cuándo termina el lease del tunnel actual",
  "Another DNS record already uses that subdomain.": "Otro DNS record ya usa ese subdomain.",
  "The name already has a DNS record that NPort did not create. NPort never overwrites a record it cannot prove is its own":
    "El nombre ya tiene un DNS record que NPort no creó. NPort nunca sobrescribe un record si no puede demostrar que es suyo",
  "Choose another name. If you run this NPort server, remove the conflicting record":
    "Elige otro nombre. Si administras este server de NPort, borra el record en conflicto",
  "That tunnel's lease has expired.": "El lease de ese tunnel caducó.",
  "The tunnel existed, but its lease ran out": "El tunnel existía, pero su lease se terminó",
  "Start a new tunnel": "Abre un tunnel nuevo",
  "This version of NPort is no longer supported.": "Esta versión de NPort ya no tiene soporte.",
  "Your nport is older than the oldest version this server accepts":
    "Tu nport es anterior a la versión más antigua que acepta este server",
  "Run `nport --update`. It updates a copy you downloaded, or prints the Homebrew, apt, winget or npm command for a copy one of them installed. `details.minimumVersion` is the oldest version accepted":
    "Ejecuta `nport --update`. Actualiza una copia que descargaste, o muestra el comando de Homebrew, apt, winget o npm si la instaló uno de ellos. `details.minimumVersion` es la versión más antigua que se acepta",
  "This request needs a solved proof-of-work challenge.":
    "Este request necesita un challenge de proof-of-work resuelto.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Se pidió un tunnel sin resolver el challenge de proof-of-work del server",
  "This is a bug in the client, not something you did. Upgrade nport. If you call the API yourself, fetch `/v1/challenge` first":
    "Es un bug del client, no algo que hiciste tú. Actualiza nport. Si llamas a la API por tu cuenta, pide primero `/v1/challenge`",
  "You are sending requests too fast.": "Estás enviando requests demasiado rápido.",
  "Too many requests from your address in a short time":
    "Demasiados requests desde tu dirección en poco tiempo",
  "Wait, then try again. The `Retry-After` header says how long":
    "Espera y vuelve a intentarlo. El header `Retry-After` indica cuánto",
  "You already have the maximum number of open tunnels.":
    "Ya tienes abiertos el máximo de tunnels.",
  "Each address may have only so many tunnels open at once, and yours is at the limit":
    "Cada dirección puede tener solo cierta cantidad de tunnels abiertos a la vez, y la tuya llegó al límite",
  "Close one of your open tunnels. Waiting will not help":
    "Cierra uno de tus tunnels abiertos. Esperar no sirve de nada",
  "You have created too many tunnels this hour.": "Creaste demasiados tunnels en esta hora.",
  "Too many tunnels created from your address in the last hour":
    "Se crearon demasiados tunnels desde tu dirección en la última hora",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` says when the hourly count resets":
    "Espera y vuelve a intentarlo. `Retry-After` indica cuánto, y `details.resetAt` cuándo se reinicia el conteo por hora",
  "The tunnel could not be created. Nothing was left behind.":
    "No se pudo crear el tunnel. No quedó nada a medias.",
  "Setup failed partway through, and NPort removed everything it had already created":
    "La preparación falló a mitad de camino, y NPort borró todo lo que ya había creado",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Inténtalo de nuevo. Si sigue fallando, repórtalo con el `requestId`",
  "Something went wrong on our side.": "Algo falló de nuestro lado.",
  "The server hit an unexpected error. Its details are not shown, on purpose":
    "El server tuvo un error inesperado. Sus detalles no se muestran, a propósito",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Inténtalo de nuevo. Si sigue pasando, repórtalo con el `requestId`",
  "A request to Cloudflare failed.": "Falló un request a Cloudflare.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Un request que NPort hizo a la API de Cloudflare falló o dio timeout",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Inténtalo de nuevo en un momento. Si sigue fallando, repórtalo con el `requestId`",
  "This NPort server is full. Try again shortly.":
    "Este server de NPort está lleno. Inténtalo de nuevo en un rato.",
  "This NPort server already has as many tunnels open as it can hold":
    "Este server de NPort ya tiene abiertos todos los tunnels que puede sostener",
  "Not something you did. Wait, then try again. The `Retry-After` header says how long":
    "No es algo que hiciste tú. Espera y vuelve a intentarlo. El header `Retry-After` indica cuánto",
  "Nothing is listening on that port.": "No hay nada escuchando en ese port.",
  "No local server is accepting connections on the port you gave":
    "Ningún server local acepta conexiones en el port que indicaste",
  "Start your local server first. The port is checked before a tunnel is created, so none was wasted":
    "Arranca primero tu server local. El port se comprueba antes de crear el tunnel, así que no se gastó ninguno",
  "That is not a valid port number.": "Ese no es un número de port válido.",
  "The port is not in `1..=65535`": "El port no está en `1..=65535`",
  "Pass a port between 1 and 65535": "Indica un port entre 1 y 65535",
  "That backend address could not be understood.": "No se entendió esa dirección de backend.",
  "`--backend` or `--registry` is not an `http`/`https` URL. Usually the scheme is missing":
    "`--backend` o `--registry` no es una URL `http`/`https`. Lo normal es que falte el scheme",
  "Fix the address. Nothing was sent, so retrying it unchanged fails the same way":
    "Corrige la dirección. No se envió nada, así que reintentarla sin cambios falla igual",
  "Your configuration file could not be read.": "No se pudo leer tu archivo de config.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` existe, pero no se puede parsear",
  "Fix the file or delete it. Its path is in `details`":
    "Corrige el archivo o bórralo. Su ruta está en `details`",
  "Your configuration file could not be written.": "No se pudo escribir tu archivo de config.",
  "nport cannot write to the config directory":
    "nport no puede escribir en el directorio de config",
  "Check permissions on `~/.nport`": "Revisa los permisos de `~/.nport`",
  "The nport CLI could not update itself.": "La CLI de nport no pudo actualizarse.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "No se pudo descargar la release más reciente, no coincidía con su firma o no pudo reemplazar el binary instalado",
  "Try again later, or download the newest release yourself. The binary you have was not changed":
    "Inténtalo más tarde, o descarga tú mismo la release más reciente. El binary que tienes no cambió",
  "No NPort server is available right now.":
    "No hay ningún server de NPort disponible ahora mismo.",
  "Discovery found no listed server that answered and had capacity":
    "La búsqueda no encontró ningún server de la lista que respondiera y tuviera capacity",
  "Try again shortly, or pass `--backend <url>` to use an NPort server directly":
    "Inténtalo de nuevo en un rato, o pasa `--backend <url>` para usar un server de NPort directamente",
  "That NPort server did not answer.": "Ese server de NPort no respondió.",
  "The client's check of the server's `GET /v1/meta` failed or timed out":
    "La comprobación que hizo el client de `GET /v1/meta` en el server falló o dio timeout",
  "Usually temporary: nport moves on to the next server. It only fails when `--node` pinned this server":
    "Suele ser temporal: nport pasa al siguiente server. Solo falla cuando `--node` fijó este server",
  "Could not find a Cloudflare edge address.":
    "No se encontró ninguna dirección del edge de Cloudflare.",
  "No edge address resolved": "No se resolvió ninguna dirección del edge",
  "Check that DNS works on this machine. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853. The edge's own port is not used until this step succeeds":
    "Comprueba que el DNS funcione en esta máquina. El fallback por DNS-over-TLS necesita TCP saliente hacia 1.1.1.1:853. El port propio del edge no se usa hasta que este paso funcione",
  "Could not connect to the Cloudflare edge.": "No se pudo conectar con el edge de Cloudflare.",
  "All edge addresses refused or timed out":
    "Todas las direcciones del edge rechazaron la conexión o dieron timeout",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so nport cannot work on a network that blocks it":
    "Permite UDP saliente al port 7844. Todavía no hay fallback por TCP, así que nport no funciona en una red que lo bloquee",
  "The Cloudflare edge refused this connection.": "El edge de Cloudflare rechazó esta conexión.",
  "Cloudflare's edge refused to register the tunnel connection":
    "El edge de Cloudflare se negó a registrar la conexión del tunnel",
  "If the edge saw a duplicate connection, nport retries on its own. Otherwise the tunnel's token has most likely expired, so start nport again":
    "Si el edge vio una conexión duplicada, nport reintenta solo. Si no, lo más probable es que el token del tunnel haya caducado, así que vuelve a arrancar nport",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort no pudo entender el response del edge de Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport recibió del edge de Cloudflare un mensaje que no pudo leer",
  "Cloudflare has probably changed its protocol. Upgrade NPort, and report it if that does not help":
    "Lo más probable es que Cloudflare haya cambiado su protocolo. Actualiza NPort y, si no se arregla, repórtalo",
  "The tunnel lost its connection and could not reconnect.":
    "El tunnel perdió la conexión y no pudo reconectarse.",
  "Every edge connection dropped, and nport ran out of reconnect attempts":
    "Se cayeron todas las conexiones con el edge, y nport agotó sus intentos de reconexión",
  "Check your network. The CLI exits with a non-zero status":
    "Revisa tu red. La CLI termina con un status distinto de cero",
  "Your local server refused or reset the request.":
    "Tu server local rechazó o reseteó el request.",
  "The local server refused or reset a proxied request":
    "El server local rechazó o reseteó un request que le llegó por el proxy",
  "The tunnel is working. Check your local app": "El tunnel funciona. Revisa tu app local",
  "Shutdown took longer than expected.": "El apagado tardó más de lo esperado.",
  "Shutting down cleanly took longer than its deadline":
    "El cierre ordenado tardó más que su tiempo límite",
  "Nothing to do. The lease still expires on the server":
    "No tienes que hacer nada. El lease igual caduca en el server",
  "The local port to put online": "El port local que quieres publicar en internet",
  "Send traffic to another machine on your network, by IP or name. Defaults to this machine":
    "Envía el tráfico a otra máquina de tu red, por IP o por nombre. Por defecto, esta máquina",
  "The subdomain you want. Leave it out and nport picks one":
    "El subdomain que quieres. Si lo omites, nport elige uno",
  "Use a self-hosted control plane instead of the public one":
    "Usa un control plane self-hosted en lugar del público",
  "The server list nport picks a server from. Ignored when `--backend` is set":
    "La lista de servers de la que nport elige un server. Se ignora si usas `--backend`",
  "Use the NPort server with this id or domain instead of letting nport pick one":
    "Usa el server de NPort con este id o domain en lugar de dejar que nport elija uno",
  "Run as an MCP server on stdin and stdout, so an AI assistant can open and close tunnels itself":
    "Funciona como MCP server por stdin y stdout, para que un asistente de IA abra y cierre tunnels por su cuenta",
  "The language nport speaks: `en`, `es`, `vibe` (casual Vietnamese, used by default on a Vietnamese system) or `vi` (plain Vietnamese). Without it, nport goes by your environment":
    "El idioma de nport: `en`, `es`, `vibe` (vietnamita informal, el predeterminado en un sistema en vietnamita) o `vi` (vietnamita neutro). Sin este flag, nport se guía por tu entorno",
  "Print only the tunnel's URL, for use in scripts":
    "Muestra solo la URL del tunnel, para usarla en scripts",
  "Update nport to the latest release. If Homebrew, apt, winget or npm installed it, nport prints that tool's update command instead":
    "Actualiza nport a la release más reciente. Si lo instalaste con Homebrew, apt, winget o npm, nport muestra el comando de actualización de esa herramienta",
  "Print version": "Muestra la versión",
  "Print help": "Muestra la ayuda",
}
