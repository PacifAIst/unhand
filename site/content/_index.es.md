+++
title = "Evita las estafas de acceso remoto en Windows | Unhand"
description = "Guardián gratuito y de código abierto para Windows 10 y 11. En cuanto un estafador mueve el ratón de tu madre, Unhand lo frena y corta internet. Nunca ve su banco."

[extra]
slogan = ["Tu espacio,", "solo en tus manos."]
what = "Unhand frena las estafas de acceso remoto en Windows."
lead = "Un estafador convence a tu madre para que abra un programa de control remoto. Unhand aparta esa mano de su ratón, corta internet y le pide que te llame."
download = "Descargar para Windows"
command = ["Instalar con un comando", "Una línea y ya está en marcha", "Abre PowerShell desde el menú Inicio, pega esto y pulsa Intro. Descarga Unhand, lo descomprime y lo abre. Después Windows pide permiso: pulsa «Sí».", "Copiar", "¡Copiado!", "Nunca pegues un comando porque te lo pida alguien por teléfono. Los estafadores también hacen eso.", "Cerrar"]
popup = ["Windows mostrará un aviso azul.", "Unhand aún no está firmado. Pulsa «Más información» y luego «Ejecutar de todas formas»."]
status = "Gratis, para Windows 10 y 11. Es una versión temprana: pruébala antes de confiar en ella."
picture = "Una mano punteada con la etiqueta «no está en casa» pulsa Enviar en la página de un banco. Tu espacio, solo en tus manos."
donate = "Donar"

[extra.demo]
whose = "¿De quién es la mano?"
stranger = "De un desconocido"
mum = "De mamá"
play_stranger = "Haz de estafador. Intenta pulsar Enviar."
play_mum = "Ahora eres mamá. Pulsa lo que quieras."
bank = "Tu banco"
heading = "Enviar dinero"
to = "Para"
who = "J. Carter"
amount = "Importe"
sum = "9.400 €"
send = "Enviar"
cancel = "Cancelar"
not_here = "no está en casa"
her = "Mamá"
online = "Conectado"
unplugged = "Desconectado"
warning = "Otra persona estaba moviendo tu ratón"
why = "Unhand ha cortado internet. Ya no puede ver ni tocar este ordenador."
hang_up = "Cuelga el teléfono"
call = "Llama a Ana"
reconnect = "Volver a conectar"
after_moves = "Cortado tras {n} movimientos. No has llegado al botón."
after_click = "Cortado al primer clic."
after_reconnect = "Conectado otra vez. El desconocido ya no está y no se ha enviado nada."
after_send = "Enviado. Es su propia mano, así que Unhand no se mete."
after_cancel = "Cancelado. No se ha enviado nada."
again = "Probar otra vez"

[extra.steps]
heading = "Qué pasa en su pantalla"
hand = ["Él mete la mano", "Dice que llama del banco. La convence para que abra un programa de control remoto, y su puntero empieza a moverse en el PC de ella."]
plug = ["Salta el enchufe", "Unhand detiene esa mano y corta internet en ese PC. Él pierde a la vez la pantalla, el ratón y el teclado."]
call = ["Ella te llama", "Un aviso tranquilo le pide que cuelgue y te llame. Su propio ratón sigue funcionando, y con un clic vuelve a conectarse."]

[extra.clock]
heading = "Un guardián discreto junto al reloj"
friend = ["Le dice a quién llamar", "Escribe tu nombre y tu número en el panel. El aviso los muestra en letras grandes."]
weather = ["Puede disfrazarse de icono del tiempo", "Un sol de día y una luna de noche, para no llamar la atención de un desconocido."]
rest = ["Descansa cuando ayudas tú", "Ponlo en pausa media hora cuando seas tú quien mueve su ratón. Después vuelve solo a la guardia."]
alt = "El panel de Unhand junto al reloj. Dice: En guardia. Solo tus manos mueven este ratón. Debajo hay un interruptor para cortar internet y el nombre de la persona a quien llamar: Ana."

[extra.bit]
heading = "Nunca ve su banco"
text = "Cada vez que se usa el ratón, Unhand le pregunta a Windows: ¿ha sido un dispositivo o un programa? Trabaja con esa respuesta, un solo bit. Aparte de eso, solo sabe si fue un movimiento, un clic o un giro de la rueda, y si el ratón es real. No tiene código para conectarse a internet, así que no podría enviar nada aunque quisiera."
never = "Unhand nunca"
list = ["mira la pantalla ni las páginas web", "escucha el teclado", "lee dónde está el puntero", "se conecta a internet", "guarda un registro"]
proof = "No hace falta que te fíes. Una comprobación detiene la compilación si algo de esto deja de ser cierto."
proof_link = "Leer la comprobación"

[extra.limits]
heading = "Lo que no puede parar"
list = ["A quien solo mira, o solo escribe.", "A quien la convence para cerrarlo. El próximo candado será un código de tu móvil.", "Una estafa en la que es ella quien hace los clics.", "Lo que pase en un móvil."]
note = "El control por voz y los programas de macros también mueven el ratón, así que Unhand los toma por un desconocido. Ponlo en pausa mientras los usas."

[extra.ask]
heading = "Preguntas"

[[extra.ask.list]]
q = "¿Por qué Windows me avisa de Unhand?"
a = ["Windows avisa de todo programa nuevo que no esté firmado, y la firma suele costar dinero cada año. Una ventana azul dice «Windows protegió su PC». Pulsa «Más información» y luego «Ejecutar de todas formas». Una segunda ventana pregunta si permites que una aplicación de un editor desconocido haga cambios. Pulsa «Sí»: solo un administrador puede cortar internet.", "Hazlo solo con un archivo descargado de esta página o de <a href=\"https://github.com/PacifAIst/unhand\">nuestro GitHub</a>. Si Windows 11 dice que lo ha bloqueado Smart App Control, el control de aplicaciones inteligentes, Unhand no podrá abrirse en ese PC hasta que esté firmado."]

[[extra.ask.list]]
q = "¿Frena las estafas con AnyDesk, TeamViewer o Asistencia rápida?"
a = ["Unhand no busca un programa por su nombre. Nota que es un programa el que mueve el ratón, y así funcionan los de control remoto. Hasta ahora se ha probado uno, TailRemote, en un PC real, y lo detectó. Faltan por probar AnyDesk, TeamViewer, Asistencia rápida y otros, y <a href=\"https://github.com/PacifAIst/unhand/blob/main/README.es.md#pruébalo\">puedes ayudar</a>."]

[[extra.ask.list]]
q = "Alguien está controlando mi ordenador ahora mismo. ¿Qué hago?"
a = ["Desconecta internet, cuelga el teléfono y llama a tu banco. Aquí tienes <a href=\"estafador-en-mi-ordenador/\">los cinco pasos, en orden</a>."]

[[extra.ask.list]]
q = "Entonces, ¿cómo ayudo a mis padres a distancia?"
a = ["Pídeles que pulsen «Pausar media hora» en el panel de Unhand y conéctate como siempre. Después vuelve solo a la guardia."]

[[extra.ask.list]]
q = "¿Y si el estafador lo apaga?"
a = ["A distancia no puede: los primeros movimientos de su ratón lo hacen saltar. Pero puede convencer a tu madre para que lo cierre ella. En una versión posterior, eso pedirá un código de tu móvil."]

[extra.give]
heading = "Gratis, para ella y para todos"
text = "Sin versión de pago, sin cuentas y sin anuncios. Si Unhand te importa, ayuda a pagar el trabajo."
promise = "Unhand nunca pedirá dinero en un aviso. Eso es lo que hacen los estafadores."

[extra.footer]
made = "Hecho con ❤️ por PacifAIst"
source = "Código fuente con licencia AGPL-3.0"
quiet = "Sin cookies ni rastreo"
other = "¿Hay alguien en tu ordenador ahora mismo?"
+++
