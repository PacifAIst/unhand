<p align="right"><a href="README.md">English</a> | <b>Español</b> | <a href="README.zh.md">简体中文</a></p>

<p align="center">
  <a href="https://unhand.space/es/"><img src="assets/hero.es.svg" width="880" alt="Animación: una mano punteada con la etiqueta «no está en casa» se acerca al botón Enviar de una página de banco. El cable de red salta de la pared y la mano desaparece. Un aviso tranquilo le pide que cuelgue y llame a Ana. Lo hace, y con un clic de su propia mano vuelve a conectarse."></a>
</p>

<h1 align="center">Unhand</h1>

<p align="center">
  <strong>Tu espacio, solo en tus manos.</strong><br>
  Un guardián gratuito para Windows que frena las estafas de acceso remoto.
</p>

<p align="center"><a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/donate.es.svg" height="56" alt="Donar"></a></p>

<p align="center"><a href="https://www.youtube.com/watch?v=yRqmMXKcpOg"><b>▶&#xFE0E; Míralo en 15 segundos</b></a></p>

<p align="center"><a href="https://unhand.space/es/">unhand.space</a>: haz de estafador y mira hasta dónde llegas</p>

Un hombre llama a tu madre. Dice que es de su banco y la convence para que abra un programa de control remoto, como AnyDesk o TeamViewer, «para arreglarlo». Ahora la mano de él está en el ratón, y los ahorros de ella, en la pantalla.

Unhand aparta esa mano. En cuanto una mano remota mueve el ratón, detiene el puntero y corta internet en ese PC, así que él pierde a la vez la pantalla, el ratón y el teclado. Un aviso tranquilo le pide a ella que cuelgue y te llame.

<p align="center">
  <img src="assets/panel.es.webp" width="250" alt="El panel de Unhand junto al reloj. En guardia: solo tus manos mueven este ratón. Un interruptor para cortar internet y a quién llamar: Ana.">
  <img src="assets/warning.es.webp" width="560" alt="El aviso. Otra persona estaba moviendo tu ratón. Unhand ha cortado internet. Uno, cuelga el teléfono. Dos, llama a Ana. Un botón dice: Volver a conectar.">
</p>

> [!IMPORTANT]
> Esta es una versión temprana. Hasta ahora se ha probado un programa remoto en un PC real, y lo detectó. [Pruébalo tú](#pruébalo) antes de confiar en él.

## Instalar

**Descarga [unhand.zip](https://github.com/PacifAIst/unhand/releases/latest/download/unhand.zip)**, extráelo y abre `unhand.exe`. Funciona en Windows 10 y 11.

> [!WARNING]
> **Windows te avisará dos veces.** Unhand aún no está firmado, así que Windows no lo conoce.
>
> 1. Una ventana azul dice **Windows protegió su PC**. Pulsa **Más información** y luego **Ejecutar de todas formas**.
> 2. Una segunda ventana pregunta por una aplicación de un **editor desconocido**. Pulsa **Sí**, porque solo un administrador puede cortar internet.
>
> Hazlo solo con un archivo de esta página. `gh attestation verify unhand.zip --repo PacifAIst/unhand` demuestra que GitHub compiló el tuyo a partir de este código.

Si Windows 11 dice que lo ha bloqueado **Smart App Control**, el control de aplicaciones inteligentes, Unhand no podrá abrirse en ese PC hasta que esté firmado.

**Con un comando.** Abre PowerShell, pega esta línea y pulsa Intro. Descarga Unhand, lo pone en tu carpeta de programas y lo abre:

```powershell
$z="$env:TEMP\unhand.zip"; irm https://unhand.space/unhand.zip -OutFile $z; Expand-Archive $z "$env:LOCALAPPDATA\Programs" -Force; start "$env:LOCALAPPDATA\Programs\Unhand\unhand.exe"
```

Si Windows te avisa, responde como arriba. Después, si quieres, abre Unhand junto al reloj y escribe a quién llamar. Nunca pegues un comando porque te lo pidan por teléfono.

## Por qué hace falta

En Estados Unidos, las personas de 60 años o más denunciaron pérdidas de [7.750 millones de dólares por delitos en internet en 2025](https://www.housingwire.com/articles/fbi-seniors-cybercrime-2025/), un 59 % más que el año anterior. El falso soporte técnico fue el segundo tipo más caro.

**Si está pasando ahora mismo:** desconecta internet en el ordenador, cuelga y llama al banco al número que figura en la tarjeta. En España, el [017 de INCIBE](https://www.lamoncloa.gob.es/serviciosdeprensa/notasprensa/transformacion-digital-y-funcion-publica/paginas/2026/140726-telefono-017-ayuda-ciberseguridad.aspx) ayuda gratis y de forma confidencial. [Los cinco pasos, en orden](https://unhand.space/es/estafador-en-mi-ordenador/)

## Cómo funciona

Windows marca los movimientos del ratón que [ha enviado un programa y no un dispositivo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct). Una mano remota llega como programa, así que Unhand no necesita saber cuál es.

```mermaid
flowchart LR
    A[El ratón se mueve] --> B{¿Dispositivo o programa?}
    B -- Dispositivo --> C[No molestar]
    B -- Programa --> D[Detener esa mano]
    D --> E[Cortar internet en este PC]
    E --> F[Cuelga y llama a Ana]
```

- **También nota los ratones falsos.** Algunos programas instalan su propio controlador de ratón para evitar la marca. Unhand comprueba que cada ratón cuelga de un aparato real.
- **La rueda y los botones laterales no lo hacen saltar.** Los programas que acompañan a muchos ratones giran la rueda y hacen clic por ellos. Unhand los deja en paz mientras la mano de ella está en el ratón.
- **Ella sigue al mando.** Su ratón funciona siempre y con un clic vuelve a conectarse. Si él regresa, se le corta otra vez.

## El panel junto al reloj

- **A quién llamar:** tu nombre y tu número. El aviso los muestra en letras grandes.
- **Cortar internet:** si lo apagas, Unhand sigue deteniendo la mano y mostrando el aviso.
- **Pausar media hora:** para cuando quien ayuda a distancia eres tú. Después vuelve solo a la guardia.
- **Icono junto al reloj:** puede disfrazarse del tiempo, un sol de día y una luna de noche. Solo cambian el icono y su etiqueta. En la lista de programas de Windows sigue llamándose Unhand.
- **Iniciar con Windows:** Unhand deja una copia en `Archivos de programa`, donde solo un administrador puede cambiarla.

## Pruébalo

1. Siéntate delante del PC, porque tu sesión remota también se cortará.
2. Abre Unhand, conéctate con un programa remoto desde otro dispositivo y mueve el ratón desde allí.
3. Debería aparecer el aviso. Pulsa **Volver a conectar** y [cuéntanos qué tal](../../issues/new?template=test-result.yml).

| Programa remoto | Resultado |
|---|---|
| TailRemote | Detectado |
| AnyDesk | Sin probar |
| TeamViewer | Sin probar |
| RustDesk | Sin probar |
| UltraViewer | Sin probar |
| Asistencia rápida | Sin probar |
| ScreenConnect | Sin probar |
| ToDesk | Sin probar |
| Sunlogin (向日葵) | Sin probar |
| UU Remote (UU远程) | Sin probar |

Después de cada cambio, un Windows de GitHub representa la estafa contra el programa terminado: un programa mueve el ratón, e internet tiene que cortarse y volver. Este es [el ensayo](xtask/src/rehearse.rs).

## Cero datos

| Unhand nunca | Cómo comprobarlo |
|---|---|
| Se conecta a internet | `cargo xtask zero-data` falla si el programa contiene alguna de [estas funciones de red](xtask/src/zero_data.rs) |
| Escucha el teclado ni mira la pantalla | La misma comprobación |
| Lee dónde está el puntero | La misma comprobación, o lee [el código](crates/unhand-eye/src) que vigila el ratón, menos de 500 líneas |
| Guarda un registro | La misma comprobación. Solo guarda tus ajustes, en el Registro de Windows, en `HKCU\Software\Unhand` |

Sabe si cada movimiento del ratón viene de un dispositivo o de un programa, si fue un movimiento, un clic o un giro de la rueda, y si ese ratón es real. Nada más.

El botón Donar abre una página en tu propio navegador. Unhand no tiene código para conectarse a internet.

## Lo que no puede parar

- A quien solo mira, o solo escribe, sin tocar el ratón.
- A quien la convence para pausarlo o cerrarlo. El próximo candado será un código de seis cifras de tu móvil.
- Una estafa en la que es ella quien hace los clics.
- Lo que pase en un móvil.

El control por voz, las macros y los programas que comparten un ratón entre dos PC también lo mueven, así que parecen un desconocido. Pausa Unhand mientras los usas.

## Por dentro

| Parte | Qué hace |
|---|---|
| [`unhand-core`](crates/unhand-core) | Todas las decisiones, sin código de Windows |
| [`unhand-eye`](crates/unhand-eye) | Le pregunta a Windows quién envió cada movimiento y si ese ratón es real |
| [`unhand-gate`](crates/unhand-gate) | Corta la red con el filtro del propio Windows, y la devuelve |
| [`unhand-look`](crates/unhand-look) | Dibuja todo lo que ves |
| [`unhand`](crates/unhand) | Lo junta todo, al lado del reloj |
| [`unhand-demo`](crates/unhand-demo) | `unhand-core` en el navegador, para la web |
| [`xtask`](xtask) | La comprobación de cero datos, la descarga y la web |

```sh
cargo test --workspace

# Crea la descarga
cargo xtask package

# Mueve tu ratón como lo haría un programa remoto
cargo run --package unhand-eye --example stranger

# Guarda una imagen de cada ventana
cargo run --package unhand-look --example gallery
```

Lo siguiente: el código de tu móvil, una lista pública que deje sin conexión los programas remotos conocidos, la paz con el control por voz y una descarga firmada.

## Apoya Unhand

Sin versión de pago, sin cuentas y sin anuncios. Si te importa, [ayuda a pagar el trabajo](https://whydonate.com/fundraising/support-100-free-open-source-github-repositories). Unhand nunca pedirá dinero en un aviso, porque eso es lo que hacen los estafadores.

## Licencia

[AGPL-3.0](LICENSE). Un programa que protege el ordenador de tus padres debe estar abierto a quien quiera revisarlo, y también cada copia modificada. Las [fuentes](crates/unhand-look/fonts) tienen la licencia SIL Open Font License.

---

<p align="center">
  Hecho con ❤️ por PacifAIst<br><br>
  <a href="https://whydonate.com/fundraising/support-100-free-open-source-github-repositories"><img src="assets/button.png" alt="Donar" height="84"></a>
</p>
