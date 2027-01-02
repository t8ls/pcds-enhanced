# The Planet Crafter · Servidor dedicado – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Sitio web](https://t8ls.github.io/pcds-enhanced/es/) · [Última versión](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Informar de un problema](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **Español** · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Sumas de verificación](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · Bibliotecas HTTP y TLS actualizadas. Sin cambios en la jugabilidad ni en los formatos de guardado.

Cualquier jugador puede llamar a los drones de todos los planetas desde una estación. `!pcds drones` muestra las cantidades por nivel. Las solicitudes prioritarias pueden recibir tareas sin asignar. Vuelve a abrir la lista de teletransportadores para ver el nuevo orden.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Opciones del servidor → Alcance de fabricación auto. (×) (1–10). Valor inicial 1×. Con 2×, el fabricante automático y la incubadora T2 alcanzan 40 m y la plataforma de lanzamiento T2, 30 m. El círculo del juego no cambia.

Aloja un mundo compartido de The Planet Crafter en Windows o Linux. Mientras el servidor siga activo, tus amigos podrán entrar por Steam aunque tú no estés jugando.

**The Planet Crafter 2.210 · Versión de Steam 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

En Windows y Linux, las instalaciones reactivadas de Magnetaris ya producen aluminio y hielo en 65 segundos y comida en 80. La herramienta magnética mueve objetos mientras el rayo está activo. Se han corregido el daño por rayos y la recogida de plasma. [Guía de instalaciones](docs/MAGNETARIS.md)

## 13 idiomas · The Planet Crafter 2.210

El lanzador ofrece los 13 idiomas de la interfaz del juego. Empieza en inglés. Cambia de idioma arriba sin reiniciar el servidor ni perder los cambios pendientes.

Añade archivos JSON en UTF-8 a `Languages` y vuelve a abrir la lista. Los textos que falten aparecerán en inglés. Los registros del servidor y los diálogos de Windows conservan su propio idioma. [Guía (EN)](packaging/windows/MUI-WORLDS.md)

### Mundos → Gestión avanzada de mundos

Con el servidor detenido puedes crear puntos de control, restaurar copias de seguridad o cargar un punto de control como un mundo independiente.

> Las transferencias son experimentales. Prueba solo con copias y guarda una copia de seguridad independiente. En una prueba de ida y vuelta con dos jugadores en Prime se conservaron los inventarios, pero el juego puso el ID del anfitrión a 0 y el servidor asignó ese papel al otro jugador.

## Cambios en el juego cooperativo

Corregimos el crecimiento de las algas en Prime, Skeo y Toxicity, la visibilidad de los animales y un problema que dejaba el róver en el aire hasta que alguien subía. Las transferencias respetan los filtros de las máquinas. Al unir módulos se reembolsan las puertas y ventanas retiradas. Cada planeta conserva sus propias reglas de progreso.

## Instalación

Necesitas tu propia instalación de Steam de la versión indicada. Los archivos del juego y las bibliotecas de Valve no están incluidos. Antes de actualizar, guarda la partida, detén el servidor y haz una copia de la carpeta de datos.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. Instala .NET Framework 4.8 y el entorno de ejecución de Visual C++ x64. Extrae el ZIP en una carpeta nueva con permiso de escritura y abre `PCDS-Launcher.exe`.
2. Selecciona la carpeta del juego en Steam y otra para los datos. Carga la configuración de esa carpeta, aplícala e inicia un mundo de prueba. Comparte el código de invitación en privado y deja abierto el lanzador.

**Opciones del servidor → Cargar ajustes de carpeta → Aplicar → Resumen → Iniciar**

El lanzador te guía para localizar el cargador de Steamworks. La administración es local. Esta versión de Windows no admite complementos WASM de terceros ni actualizaciones en caliente.

[Guía (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Opciones del servidor / Resumen</summary>

![Opciones del servidor](https://t8ls.github.io/pcds-enhanced/launcher-es-1.png)

![Resumen](https://t8ls.github.io/pcds-enhanced/launcher-es-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

Se requiere glibc 2.35 o posterior. Extrae el ZIP en un directorio nuevo y ejecuta `bash pcds-setup.sh` como usuario normal. El servicio del sistema es opcional.

[Guía (EN)](INSTALL.md) · [Guía (DE)](INSTALL.de.md)

## Preguntas frecuentes

**¿Hace falta instalar un mod?**

Usa el cliente normal de Steam con la misma versión. En Windows se entra por invitación de Steam. No se admite la conexión directa por IP.

**¿Puedo usar una partida guardada?**

Importa una copia JSON en una carpeta de datos separada. No compartas la carpeta de guardado del juego con el servidor.

**¿Se puede pausar un mundo vacío?**

Pausar si no hay jugadores · Activa esta opción para detener el tiempo del mundo sin impedir nuevas conexiones.

## [Informar de un problema](https://github.com/t8ls/pcds-enhanced/issues/new)

Indica el sistema operativo, la versión, el planeta y los pasos para reproducir el problema. Oculta los códigos de invitación y las rutas privadas.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Licencia

Proyecto comunitario no oficial basado en el trabajo de perara y los colaboradores de PCDS, sin afiliación con Miju Games ni Valve.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Licencia](LICENSE) · [Avisos de terceros](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
