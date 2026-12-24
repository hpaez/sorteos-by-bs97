## Anuncio en el chat («Copiar para el chat» y el bot)

winners-announcement = { $count ->
    [one] 🎉 Ganador del sorteo: { $list }
   *[other] 🎉 Ganadores del sorteo: { $list }
}
winner-with-count = { $name } × { $count }
chests-winners = 🎁 Cofres de Streamloots: { $list }
chests-claim = Ganadores: entren a { $url } con su cuenta de Twitch para recibir sus cofres. ¿Aún no tienes cuenta en Streamloots? Créala ahí mismo con Twitch, toma un minuto.

## Por qué alguien no participa

ineligible-blacklisted = En blacklist
ineligible-banned = Baneado
ineligible-streamer = Streamer
ineligible-moderator = Moderador
ineligible-previous-winner = Ya ganó antes
ineligible-not-subscriber = No es sub
ineligible-no-keyword = No escribió { $keyword }
ineligible-inactive = Inactivo
ineligible-no-messages = Sin mensajes
ineligible-left-chat = Ya no está en el chat
ineligible-chatted-after-close = Escribió después del cierre

## Estado de respuesta del ganador

response-waiting = Debe escribir: { $minutes }:{ $seconds }
response-waiting-no-limit = Esperando que escriba…
response-responded = Respondió en el chat ✓
response-late = Respondió tarde
response-no-response = No respondió · puedes re-sortear
response-rerolled = (re-sorteado { $count })

## Anuncios del bot en el chat

announce-keyword-open = 🎟️ ¡Sorteo abierto! Escribe { $keyword } en el chat para participar.
announce-keyword-closed = ⏹️ Inscripciones cerradas. ¡Suerte!

## Errores

error-draw-in-progress = Espera a que termine el sorteo en curso.
error-entries-already-open = Las inscripciones ya están abiertas.
error-entries-not-open = Las inscripciones no están abiertas.
error-no-draw-pending = No hay un sorteo en curso.
prize-numbered = Premio { $number }
draw-shortfall = Solo se pudieron entregar { $awarded } de { $requested } premios: no participa suficiente gente.
error-no-eligible-entrants = Todavía nadie puede participar. Revisa las reglas o espera al chat.
error-not-a-winner = Esa persona ya no está entre los ganadores.
error-no-other-entrants = No quedan otros participantes elegibles.
error-not-enough-entrants = { $available ->
    [0] No quedan participantes que no hayan ganado ya.
   *[other] Solo quedan { $available } participantes que no han ganado; faltan para { $needed } premios.
}
error-no-log = Todavía no ha fallado nada, así que no hay registro de errores.
error-chat-not-found = El canal { $channel } no existe en Twitch. Revisa su nombre en la configuración.
error-chat-refused = Twitch no dejó leer el chat de { $channel }.
error-store-unreadable = No se pudo leer { $file }; se usan los valores por defecto.
error-store-corrupt = { $file } estaba dañado; se guardó como { $file }.corrupt y se usan los valores por defecto.
error-store-unwritable = No se pudo guardar { $file }. La copia anterior sigue intacta.
error-vault-unavailable = El Administrador de credenciales de Windows no está disponible. Tendrás que iniciar sesión de nuevo la próxima vez.
error-vault-corrupt = La sesión de Twitch guardada estaba dañada. Inicia sesión de nuevo.
error-sign-in-network = No se pudo contactar a Twitch. Revisa tu conexión e inténtalo de nuevo.
error-sign-in-expired = El código venció antes de aprobarlo. Pide uno nuevo.
error-sign-in-failed = Twitch no aceptó el inicio de sesión. Inténtalo de nuevo en un momento.
error-announce-signed-out = Inicia sesión con Twitch para que el bot pueda escribir en el chat.
error-announce-not-allowed = El bot no puede escribir en este canal. Inicia sesión como streamer o moderador y autoriza al bot.
error-announce-dropped = Twitch retuvo el mensaje del bot: { $reason }
error-announce-rate-limited = Demasiados anuncios seguidos; espera un minuto.
error-announce-unavailable = No se puede contactar al bot ahora. El sorteo sigue sin anuncios.

## Ventana

ui-title = Sorteos by BS97
ui-language = Idioma
ui-language-system = Usar configuración del sistema
ui-theme = Tema de la aplicación
ui-theme-system = Usar configuración del sistema
ui-theme-dark = Oscuro
ui-theme-light = Claro
ui-version = Versión { $version }
ui-reading-channel = Leyendo el chat de { $channel }.
ui-signed-in-as = Sesión iniciada como { $login }.
ui-sign-out = Cerrar sesión

## Asistente de primer arranque

setup-welcome = Bienvenido a Sorteos by BS97
setup-intro = Vamos a conectar la app con tu canal. Toma un minuto.
setup-sign-in-why = Iniciar sesión con Twitch permite ver quién está mirando y que el bot Sorteos_by_BS97 anuncie a los ganadores. Tu contraseña nunca pasa por la app.
setup-sign-in = Iniciar sesión con Twitch
setup-skip = Seguir sin iniciar sesión
setup-code-title = Aprueba la app en Twitch
setup-code-steps = Abre twitch.tv/activate, inicia sesión si te lo pide y escribe este código:
setup-open-twitch = Abrir Twitch
setup-waiting = Esperando tu aprobación… El código sirve por { $minutes } minutos.
setup-new-code = Pedir un código nuevo
setup-back = Volver
setup-channel-title = Tu canal
setup-channel-help = Escribe el nombre del canal cuyo chat debe leer la app. Puedes iniciar sesión más tarde.
setup-save = Guardar

## Columna de configuración

settings-who = Quién participa
settings-entry-active = Activos en el chat
settings-entry-keyword = Palabra clave
settings-window = Escribió en los últimos
settings-window-all = Todo el stream
settings-minutes = { $count } min
settings-seconds = { $count } s
settings-entry-active-hint = Participa cualquiera que haya escrito en el chat dentro de ese tiempo.
settings-keyword = Palabra clave
settings-keyword-anywhere = Contarla en cualquier parte del mensaje
settings-entry-keyword-hint = Solo participa quien escriba { $keyword } mientras las inscripciones están abiertas.
settings-prizes = Premios
settings-prize-count = Cantidad de premios
settings-dist-question = ¿Cómo se entregan los premios?
settings-prize-names = Nombres de los premios (opcional, uno por línea)
settings-rules = Reglas
settings-luck = Suerte de subs: { $luck }×
settings-subs-only = Solo suscriptores
settings-no-owner = Excluir al streamer
settings-no-mods = Excluir moderadores
settings-exclude-prev = Excluir ganadores de sorteos anteriores
settings-include-viewers = Incluir a quienes miran sin escribir
settings-needs-sign-in = Inicia sesión con Twitch para usar esto.
settings-announce = El bot anuncia en el chat
settings-reply-time = Tiempo para responder
settings-reply-unlimited = Sin límite

## Blacklist e historial

blacklist-title = Blacklist ({ $count })
blacklist-empty = No hay nadie bloqueado.
blacklist-remove = Quitar seleccionados
blacklist-restore-bots = Restaurar bots conocidos
blacklist-bots-restored = Bots conocidos agregados a la blacklist.
blacklist-placeholder = nombre1, nombre2…
blacklist-block = Bloquear
blacklist-invalid = Nombres no válidos en Twitch, no se agregaron: { $names }
history-title = Historial
history-empty = Todavía no hay sorteos.

## Modos de reparto (0 Single, 1 Normal, 2 Even, 3 Chaotic, 4 Biased)

dist-0-title = Un ganador se lleva todo
dist-0-short = todo para una persona
dist-0-hint = Se sortea una sola persona y se lleva todos los premios. La suerte de subs sí cuenta.
dist-1-title = Normal
dist-1-short = ganadores distintos
dist-1-hint = Cada premio va a una persona distinta y nadie gana dos veces. Todos tienen la misma probabilidad (salvo la suerte de subs, si la activas). Si hay más premios que participantes, sobran premios.
dist-2-title = Paritario
dist-2-short = reparto equitativo
dist-2-hint = Reparte los premios de la forma más pareja posible: nadie recibe más de un premio de diferencia respecto de otro. Si hay más premios que participantes, todos ganan algo. Quién recibe los premios que sobran se decide al azar. No usa la suerte de subs.
dist-3-title = Caótico
dist-3-short = se puede repetir ganador
dist-3-hint = Cada premio se sortea por separado entre todos los participantes. Una misma persona puede ganar varias veces, o incluso todos los premios. La suerte de subs sí cuenta.
dist-4-title = Biased
dist-4-short = más chances a los más activos
dist-4-hint = Cada premio va a una persona distinta, pero quien participa más en el chat tiene más boletos: 1 boleto base más 1 por cada minuto distinto en que escribió (máximo 10). Escribir muchas veces en el mismo minuto no suma más, así que el spam no da ventaja. La suerte de subs multiplica esos boletos.
chat-connect = Conectar al chat
chat-disconnect = Desconectar
chat-status-connecting = Conectando…
chat-status-live = Leyendo el chat
chat-status-reconnecting = Reconectando…
chat-status-channelNotFound = Ese canal no existe
chat-status-refused = Twitch rechazó la conexión
chat-status-off = Sin leer el chat
participants-title = Participantes
participants-counters = { $eligible } de { $seen } pueden participar · { $tickets } boletos
participants-search = Buscar por nombre
participants-only-eligible = Solo quienes participan
participants-empty = Aún no hay nadie. Conéctate al chat o agrega personas a mano.
participants-tickets = { $tickets } boletos · { NUMBER($chance, maximumFractionDigits: 1) }%
participants-manual = a mano
participants-block = Bloquear
participants-remove-manual = Quitar de la lista
participants-clear-chat = Borrar actividad del chat
participants-add-placeholder = Agregar a mano: nombre1, nombre2…
participants-add = Agregar
participants-added = { $count ->
    [one] 1 persona agregada.
   *[other] { $count } personas agregadas.
}
stage-open = Inscripciones abiertas
stage-closed = Inscripciones cerradas
stage-drawing = Sorteando…
stage-revealed = Y los ganadores son…
stage-entrants = { $count ->
    [one] 1 persona en la tómbola
   *[other] { $count } personas en la tómbola
}
stage-close = Cerrar inscripciones
stage-reopen = Volver a abrir
stage-draw = Sortear
stage-draw-again = Sortear de nuevo
stage-new-round = Nuevo sorteo
stage-skip = Saltar animación
stage-empty = La tómbola está vacía. Espera al chat o agrega personas a mano.
winner-chance = { NUMBER($chance, maximumFractionDigits: 1) }% de probabilidad
winner-reroll = Volver a sortear
winner-copy = Copiar para el chat
winner-copied = Copiado ✓
demo-start = Probar una demo
demo-running = Demo: espectadores inventados están chateando
status-ok = Todo en orden
status-dismiss = Ocultar
status-open-log = Registro de errores
nav-label = Secciones
nav-giveaway = Sorteo
nav-rules = Reglas del sorteo
nav-blacklist = Blacklist
nav-history = Historial
nav-settings = Ajustes
nav-signed-out = Sin iniciar sesión
app-settings-appearance = Apariencia e idioma
app-settings-channel = Canal
app-settings-channel-saved = Ahora se lee el chat de { $channel }.
app-settings-account = Cuenta de Twitch
app-settings-help = Ayuda
app-settings-log-help = Cada problema que mostró la app queda guardado con su hora. Manda este archivo cuando reportes uno.
nav-chests = Cofres Streamloots
chests-intro = Sortea cofres de Streamloots entre quienes participan. Cada persona puede ganar más de uno; las reglas del sorteo y la blacklist siguen valiendo.
chests-count = Cofres a regalar
chests-pool = Quién puede ganar
chests-pool-everyone = Todos los que participan
chests-pool-subs = Solo suscriptores
chests-draw = Sortear cofres
chests-progress = { $given } de { $total } cofres regalados
chests-how-to-gift = Streamloots no deja que las apps regalen cofres, así que regala cada uno desde tu panel de Streamloots y márcalo aquí. Si no encuentras a un ganador allí, aún no tiene cuenta en Streamloots: publica el mensaje en el chat para que se la cree con Twitch.
chests-count-of = { $count ->
    [one] 1 cofre
   *[other] { $count } cofres
}
chests-copy-name = Copiar nombre
chests-open-streamloots = Abrir Streamloots
chests-copy-message = Copiar mensaje para el chat
chests-clear = Limpiar lista
chests-message-preview = Ver el mensaje para el chat
app-settings-streamloots = Streamloots
app-settings-streamloots-help = Tu página de Streamloots, donde los ganadores reciben sus cofres. Es el nombre de tu canal salvo que escribas otro. Streamloots aún no tiene inicio de sesión para apps, así que no hay nada que conectar.
app-settings-streamloots-saved = Página de Streamloots: streamloots.com/{ $page }

## Actualizaciones

update-available = Está disponible la versión { $version }
update-restart-hint = Al instalarla, la app se cierra y se vuelve a abrir. Tu configuración se conserva; la lectura del chat empieza de nuevo.
update-install = Actualizar y reiniciar
update-installing = Descargando…
update-later = Más tarde
error-update-giveaway = Hay un sorteo en curso o cofres por regalar. Termina primero, o actualiza la próxima vez que abras la app.
error-update-download = No se pudo descargar la versión nueva. Revisa tu conexión e inténtalo de nuevo.
error-update-install = No se pudo instalar la versión nueva. Inténtalo de nuevo o descárgala desde GitHub.
