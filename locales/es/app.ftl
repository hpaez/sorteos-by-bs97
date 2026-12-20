## Anuncio en el chat («Copiar para el chat» y el bot)

winners-announcement = { $count ->
    [one] 🎉 Ganador del sorteo: { $list }
   *[other] 🎉 Ganadores del sorteo: { $list }
}
winner-with-count = { $name } × { $count }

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
error-no-eligible-entrants = Todavía nadie puede participar. Revisa las reglas o espera al chat.
error-not-a-winner = Esa persona ya no está entre los ganadores.
error-no-other-entrants = No quedan otros participantes elegibles.
error-not-enough-entrants = { $available ->
    [0] No quedan participantes que no hayan ganado ya.
   *[other] Solo quedan { $available } participantes que no han ganado; faltan para { $needed } premios.
}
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
ui-language-system = El de Windows
ui-version = Versión { $version }
ui-coming-soon = La pantalla del sorteo viene en camino.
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
