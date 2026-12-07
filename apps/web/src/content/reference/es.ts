/** Error-code pages and the CLI reference in Spanish, keyed by the English sentence (ADR-0104). */
export const REFERENCE: Readonly<Record<string, string>> = {
  "The request body is not valid.": "El cuerpo de la petición no es válido.",
  "Body is not valid JSON, or fails schema validation":
    "El cuerpo no es JSON válido, o no supera la validación del esquema",
  "Upgrade the client; this is a bug if it happens from an official build":
    "Actualiza el cliente; si ocurre con una compilación oficial, es un error",
  "That subdomain is not allowed.": "Ese subdominio no está permitido.",
  "The name breaks one of the subdomain rules":
    "El nombre incumple una de las reglas de subdominio",
  "Choose a name of 3–63 characters — `a-z`, `0-9` and `-`, starting and ending with a letter or digit. `details.reason` names the rule it broke":
    "Elige un nombre de 3 a 63 caracteres — `a-z`, `0-9` y `-`, que empiece y termine con una letra o un dígito. `details.reason` indica la regla que incumplió",
  "The proof-of-work solution is not valid.": "La solución de la prueba de trabajo no es válida.",
  "Nonce does not satisfy the challenge, or the challenge HMAC does not verify":
    "El nonce no satisface el desafío, o el HMAC del desafío no se verifica",
  "Re-fetch a challenge and re-solve; a client bug if repeated":
    "Pide un desafío nuevo y vuelve a resolverlo; si se repite, es un error del cliente",
  "The proof-of-work challenge has expired.": "El desafío de prueba de trabajo ha caducado.",
  "Challenge is past its validity window": "El desafío está fuera de su periodo de validez",
  "Fetch a new challenge": "Pide un desafío nuevo",
  "That subdomain is reserved.": "Ese subdominio está reservado.",
  "Name is on the reserved list": "El nombre está en la lista de reservados",
  "Choose another name": "Elige otro nombre",
  "That owner token does not match this tunnel.":
    "Ese token de propietario no corresponde a este túnel.",
  "The request did not carry this tunnel's owner token, or carried a different one":
    "La petición no llevaba el token de propietario de este túnel, o llevaba otro",
  "Only the client that created a tunnel can change or close it. Use that client, or wait for the tunnel to expire":
    "Solo el cliente que creó un túnel puede cambiarlo o cerrarlo. Usa ese cliente, o espera a que el túnel caduque",
  "The registry refused this node registration.": "El registro rechazó el alta de este nodo.",
  "The node's domain proof is missing or wrong, or the registry could not reach the node's `/v1/meta`":
    "Falta la prueba de dominio del nodo o es incorrecta, o el registro no pudo alcanzar el `/v1/meta` del nodo",
  "Publish the `_nport-node` TXT record that proves you control the node's domain (`docs/SELF_HOSTING.md` in the NPort repository). `details.reason` says which check failed":
    "Publica el registro TXT `_nport-node` que demuestra que controlas el dominio del nodo (`docs/SELF_HOSTING.md` en el repositorio de NPort). `details.reason` indica qué comprobación falló",
  "No tunnel exists for that subdomain.": "No existe ningún túnel para ese subdominio.",
  "No tunnel with that name exists": "No existe ningún túnel con ese nombre",
  "Nothing to do; it may already have expired": "No hay nada que hacer; puede que ya haya caducado",
  "That subdomain is currently in use.": "Ese subdominio está en uso ahora mismo.",
  "Someone else has a tunnel on that name right now":
    "Otra persona tiene ahora mismo un túnel con ese nombre",
  "Choose another name, or wait until it is free. `details.expiresAt` says when the current tunnel's lease ends":
    "Elige otro nombre, o espera a que quede libre. `details.expiresAt` indica cuándo termina la concesión del túnel actual",
  "A conflicting DNS record exists for that subdomain.":
    "Ya existe un registro DNS que entra en conflicto con ese subdominio.",
  "That name already has a DNS record NPort did not create, and NPort never overwrites a record it cannot prove is its own":
    "Ese nombre ya tiene un registro DNS que NPort no creó, y NPort nunca sobrescribe un registro que no puede demostrar que es suyo",
  "Choose another name. If you run this node, remove the conflicting record":
    "Elige otro nombre. Si administras este nodo, elimina el registro en conflicto",
  "That tunnel's lease has expired.": "La concesión de ese túnel ha caducado.",
  "The tunnel existed, but its lease ran out": "El túnel existía, pero se agotó su concesión",
  "Start a new tunnel": "Abre un túnel nuevo",
  "This version of NPort is no longer supported.": "Esta versión de NPort ya no es compatible.",
  "Your nport is older than the oldest version this server accepts":
    "Tu nport es más antiguo que la versión más antigua que acepta este servidor",
  "Upgrade with `npm i -g nport@latest`. `details.minimumVersion` is the oldest version accepted":
    "Actualiza con `npm i -g nport@latest`. `details.minimumVersion` es la versión más antigua aceptada",
  "This request requires a proof-of-work challenge.":
    "Esta petición requiere un desafío de prueba de trabajo.",
  "A tunnel was requested without solving the server's proof-of-work challenge":
    "Se pidió un túnel sin resolver el desafío de prueba de trabajo del servidor",
  "A client bug, not something you did: upgrade nport. API clients fetch `/v1/challenge` first":
    "Es un error del cliente, no algo que hicieras tú: actualiza nport. Los clientes de la API piden primero `/v1/challenge`",
  "Too many requests. Please slow down.": "Demasiadas peticiones. Ve más despacio.",
  "Too many requests from your address in a short time":
    "Demasiadas peticiones desde tu dirección en poco tiempo",
  "Wait, then try again. The `Retry-After` header says how long":
    "Espera y vuelve a intentarlo. La cabecera `Retry-After` indica cuánto",
  "You already have the maximum number of open tunnels.":
    "Ya tienes el número máximo de túneles abiertos.",
  "You already have the most tunnels allowed open at once from your address":
    "Ya tienes abiertos a la vez todos los túneles que se permiten desde tu dirección",
  "Close one of your open tunnels. Waiting will not help":
    "Cierra uno de tus túneles abiertos. Esperar no servirá",
  "You have created too many tunnels this hour.": "Has creado demasiados túneles en esta hora.",
  "Too many tunnels created from your address in the last hour":
    "Demasiados túneles creados desde tu dirección en la última hora",
  "Wait, then try again. `Retry-After` says how long, and `details.resetAt` when the hourly count resets":
    "Espera y vuelve a intentarlo. `Retry-After` indica cuánto, y `details.resetAt` cuándo se reinicia el recuento por hora",
  "The tunnel could not be created. Nothing was left behind.":
    "No se pudo crear el túnel. No quedó nada a medias.",
  "Setting up the tunnel failed partway, and everything already created was cleaned up":
    "La creación del túnel falló a mitad de camino, y todo lo que ya se había creado se limpió",
  "Try again. If it keeps failing, report it with the `requestId`":
    "Inténtalo de nuevo. Si sigue fallando, repórtalo con el `requestId`",
  "Something went wrong on our side.": "Algo salió mal por nuestra parte.",
  "An unexpected error on the server. Its details are never shown, on purpose":
    "Un error inesperado en el servidor. Sus detalles nunca se muestran, a propósito",
  "Try again. If it keeps happening, report it with the `requestId`":
    "Inténtalo de nuevo. Si sigue pasando, repórtalo con el `requestId`",
  "An upstream provider request failed.": "Falló una petición a un proveedor externo.",
  "A request NPort made to Cloudflare's API failed or timed out":
    "Una petición que NPort hizo a la API de Cloudflare falló o agotó el tiempo de espera",
  "Try again in a moment. If it keeps failing, report it with the `requestId`":
    "Inténtalo de nuevo en un momento. Si sigue fallando, repórtalo con el `requestId`",
  "NPort is at capacity. Please try again shortly.":
    "NPort está al límite de su capacidad. Inténtalo de nuevo en breve.",
  "This NPort server already has as many tunnels open as it can hold":
    "Este servidor de NPort ya tiene abiertos tantos túneles como puede sostener",
  "Not something you did. Wait, then try again; the `Retry-After` header says how long":
    "No es algo que hicieras tú. Espera y vuelve a intentarlo; la cabecera `Retry-After` indica cuánto",
  "Nothing is listening on that port.": "No hay nada escuchando en ese puerto.",
  "Nothing is listening on the requested port": "No hay nada escuchando en el puerto solicitado",
  "Start the local server first. Checked **before** provisioning, so no tunnel is wasted":
    "Arranca primero el servidor local. Se comprueba **antes** de aprovisionar, así que no se desperdicia ningún túnel",
  "That is not a valid port number.": "Ese no es un número de puerto válido.",
  "Port is not in `1..=65535`": "El puerto no está en `1..=65535`",
  "Fix the argument": "Corrige el argumento",
  "That backend address could not be understood.": "No se pudo entender esa dirección de backend.",
  "`--backend` or `--registry` is not an `http`/`https` URL — a missing scheme is the usual cause":
    "`--backend` o `--registry` no es una URL `http`/`https` — la causa habitual es que falta el esquema",
  "Fix the address; nothing was sent, so retrying it unchanged fails the same way":
    "Corrige la dirección; no se envió nada, así que reintentarla sin cambios fallará igual",
  "Your configuration file could not be read.": "No se pudo leer tu archivo de configuración.",
  "`~/.nport/config.toml` exists but cannot be parsed":
    "`~/.nport/config.toml` existe pero no se puede analizar",
  "Fix or delete it; the path is in `details`": "Corrígelo o bórralo; la ruta está en `details`",
  "Your configuration file could not be written.":
    "No se pudo escribir tu archivo de configuración.",
  "Cannot write the config directory": "No se puede escribir en el directorio de configuración",
  "Check permissions on `~/.nport`": "Revisa los permisos de `~/.nport`",
  "The nport CLI could not update itself.": "La CLI de nport no pudo actualizarse.",
  "The newest release could not be fetched, did not match its signature, or could not replace the installed binary":
    "No se pudo descargar la versión más reciente, no coincidía con su firma o no pudo reemplazar el binario instalado",
  "Try again later, or download the newest release by hand; the binary you have is unchanged":
    "Inténtalo más tarde, o descarga a mano la versión más reciente; el binario que tienes no ha cambiado",
  "No NPort node is available right now.": "No hay ningún nodo de NPort disponible ahora mismo.",
  "Discovery found no listed node that answered and had capacity":
    "El descubrimiento no encontró ningún nodo listado que respondiera y tuviera capacidad",
  "Try again shortly, or pass `--backend <url>` to use a node directly":
    "Inténtalo de nuevo en breve, o pasa `--backend <url>` para usar un nodo directamente",
  "That NPort node did not answer.": "Ese nodo de NPort no respondió.",
  "The client's own probe of a node's `GET /v1/meta` failed or timed out":
    "La comprobación que el propio cliente hizo de `GET /v1/meta` en un nodo falló o agotó el tiempo de espera",
  "Usually transient, and nport moves on to the next node. Only fatal when `--node` pinned this one":
    "Suele ser pasajero, y nport pasa al siguiente nodo. Solo es fatal cuando `--node` fijó este",
  "Could not find a Cloudflare edge address.":
    "No se encontró ninguna dirección del borde de Cloudflare.",
  "No edge address resolved": "No se resolvió ninguna dirección del borde",
  "Check DNS resolution. The DNS-over-TLS fallback needs outbound TCP to 1.1.1.1:853, and the edge's own port is not reached until this step succeeds":
    "Revisa la resolución DNS. El respaldo de DNS sobre TLS necesita TCP saliente hacia 1.1.1.1:853, y el puerto propio del borde no se alcanza hasta que este paso tiene éxito",
  "Could not connect to the Cloudflare edge.": "No se pudo conectar con el borde de Cloudflare.",
  "All edge addresses refused or timed out":
    "Todas las direcciones del borde rechazaron la conexión o agotaron el tiempo de espera",
  "Allow outbound UDP to port 7844. There is no TCP fallback yet, so a network that blocks it cannot be worked around client-side":
    "Permite UDP saliente al puerto 7844. Todavía no hay respaldo por TCP, así que una red que lo bloquea no se puede sortear desde el cliente",
  "The Cloudflare edge refused this connection.": "El borde de Cloudflare rechazó esta conexión.",
  "Cloudflare's edge refused to register the tunnel connection":
    "El borde de Cloudflare se negó a registrar la conexión del túnel",
  "A duplicate connection is retried automatically. Otherwise the tunnel's token has most likely expired: start nport again":
    "Una conexión duplicada se reintenta automáticamente. Si no, lo más probable es que el token del túnel haya caducado: vuelve a arrancar nport",
  "NPort could not understand the Cloudflare edge's response.":
    "NPort no pudo entender la respuesta del borde de Cloudflare.",
  "nport received a message from Cloudflare's edge that it could not read":
    "nport recibió del borde de Cloudflare un mensaje que no pudo leer",
  "**Likely a Cloudflare protocol change.** Upgrade NPort; if that does not help, report it":
    "**Probablemente un cambio de protocolo de Cloudflare.** Actualiza NPort; si eso no ayuda, repórtalo",
  "The tunnel connection was lost and could not be re-established.":
    "Se perdió la conexión del túnel y no se pudo restablecer.",
  "All edge connections dropped and reconnection was exhausted":
    "Se cayeron todas las conexiones con el borde y se agotaron los reintentos de reconexión",
  "Check the network; the CLI exits non-zero":
    "Revisa la red; la CLI termina con un código distinto de cero",
  "Your local server refused or reset the request.":
    "Tu servidor local rechazó o reinició la petición.",
  "The local server refused or reset a proxied request":
    "El servidor local rechazó o reinició una petición reenviada",
  "The tunnel is fine; the local app is not": "El túnel está bien; la app local no",
  "Shutdown took longer than expected.": "El cierre tardó más de lo esperado.",
  "Graceful shutdown exceeded its deadline": "El cierre ordenado superó su plazo",
  "Informational; the lease still expires server-side":
    "Solo informativo; la concesión sigue caducando en el servidor",
  "The local port to expose": "El puerto local que quieres exponer",
  "The host to forward to: an IP or a name on your network. Defaults to this machine":
    "El host al que reenviar: una IP o un nombre de tu red. Por defecto, esta máquina",
  "The subdomain to claim. Omit to have one generated":
    "El subdominio que quieres reservar. Omítelo para que se genere uno",
  "The control plane to use. For a self-hosted deployment instead of the public one":
    "El plano de control que se usará. Para una instalación autoalojada en lugar de la pública",
  "The node directory to discover through. Ignored when `--backend` is given":
    "El directorio de nodos donde descubrir nodos. Se ignora si se da `--backend`",
  "Pin a specific node by id, instead of letting nport choose":
    "Fija un nodo concreto por su id, en lugar de dejar que nport elija",
  "Interface language: `en`, `es`, `vibe` (playful Vietnamese, the default on a Vietnamese locale), or `vi` (plain Vietnamese). Detected from the environment when omitted":
    "Idioma de la interfaz: `en`, `es`, `vibe` (vietnamita desenfadado, el predeterminado en un entorno en vietnamita) o `vi` (vietnamita formal). Si se omite, se detecta del entorno",
  "Print the tunnel's URL and nothing else. For scripts":
    "Imprime solo la URL del túnel y nada más. Para scripts",
  "Update nport to the newest release. A Homebrew, apt, winget or npm install is told its own command":
    "Actualiza nport a la versión más reciente. A una instalación con Homebrew, apt, winget o npm se le indica su propio comando",
  "Print version": "Imprime la versión",
  "Print help": "Imprime la ayuda",
}
