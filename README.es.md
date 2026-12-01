<h1 align="center">Quiet</h1>

<p align="center">
  <b>Notas rápidas y tranquilas que viven en tu ordenador.</b><br>
  Una app de notas nativa hecha con Rust + GPUI: carpetas de verdad, Markdown que se formatea solo y una pizarra dentro de tus notas. Gratis y de código abierto.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · Español · <a href="README.fr.md">Français</a>
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="https://img.shields.io/github/v/release/10166/quiet-md?label=release&color=2f6feb" alt="Última versión"></a>
  <a href="https://github.com/10166/quiet-md/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/10166/quiet-md/ci.yml?label=CI" alt="Estado de CI"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey" alt="macOS, Windows y Linux">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-dea584?logo=rust" alt="Hecha con Rust y GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/10166/quiet-md?color=green" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta">
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="Descargar para macOS"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="Descargar para Windows"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="Descargar para Linux"></a>
</p>

<p align="center">
  <a href="https://quiet.md/?lang=en"><b>Sitio web</b></a> ·
  <a href="#descarga"><b>Descarga</b></a> ·
  <a href="#funciones">Funciones</a> ·
  <a href="#rendimiento">Rendimiento</a> ·
  <a href="CONTRIBUTING.md">Contribuir</a>
</p>

<p align="center">
  <img src="docs/images/readme-home.webp" width="100%" alt="Quiet sobre una pradera en pixel art: la barra lateral muestra las carpetas y la página de la carpeta principal presenta cada carpeta como una pila de tarjetas de notas con imágenes.">
</p>

> [!NOTE]
> Quiet está en **beta** y cambia rápido. Si encuentras un error o tienes una idea, [abre un issue](https://github.com/10166/quiet-md/issues), o mejor aún, envía un pull request.

## Por qué Quiet

**📁 Tus notas son archivos, sin más.** Sin cuenta, sin nube y, por defecto, nada sale a la red (salvo la comprobación opcional de actualizaciones, los recuentos de uso anónimos que la app y la herramienta de línea de comandos `quiet` envían una vez al día —solo recuentos, como cuántas veces se abrió la app; se desactivan en Ajustes › General › Estadísticas de uso anónimas— y las fuentes que tú provocas: la manuscrita para chino, japonés y coreano la primera vez que una pizarra la necesita, y una fuente de documento descargable cuando la eliges). Cada carpeta de la barra lateral es una carpeta real de tu disco, y cada nota es un archivo con el nombre de su título: `.md` para Markdown y `.xml` para documentos enriquecidos. Sincronízalas con iCloud, Git o lo que prefieras. Si algún día dejas Quiet, tus archivos siguen exactamente donde estaban.

**⚡ Nativa, y rápida.** Toda la interfaz la dibujan en la GPU Rust y [GPUI](https://www.gpui.rs/). Sin Electron, sin WebView. En una nota de un millón de caracteres, escribir cuesta unos 5 ms por fotograma, y una pantalla de 120 Hz da 8,3.

**✍️ Escribe y dibuja en el mismo sitio.** Teclea `#`, `-`, `[]` o `>` y el Markdown se formatea solo. Cuando las palabras no bastan, pon una pizarra dentro de la nota. Las notas enriquecidas se guardan en el formato DocxXML de Feishu (Lark), así que al pegar desde Feishu o desde una página web se conserva la estructura.

## Funciones

### Escribir

<p align="center">
  <img src="docs/images/readme-write.webp" width="100%" alt="Una nota larga abierta en Quiet, con encabezados, fórmulas en línea y una tabla de concentraciones de iones.">
</p>

Encabezados, listas, tareas, citas, avisos destacados, columnas, tablas con celdas combinadas, código con resaltado de sintaxis, fórmulas LaTeX, imágenes, archivos y portadas. Los atajos de Markdown funcionan mientras escribes y el menú `/` tiene todo lo demás. Menciona otra nota para enlazarla; esa nota mostrará sus referencias inversas. Las bases de datos guardan registros con campos de selección, fecha, número, fórmula, búsqueda y relación, en vistas que filtras, ordenas y agrupas; cada celda de una columna Notas es una nota de verdad. El menú … tiene Modo concentración, Modo máquina de escribir y Enfoque de párrafo, y Visualización › Acercar agranda solo el texto.

### Dibujar

<p align="center">
  <img src="docs/images/readme-board.webp" width="100%" alt="Una pizarra en Quiet: imágenes y mapas dispuestos con etiquetas manuscritas, cajas y flechas que los unen.">
</p>

Las pizarras son un tablero portado de Excalidraw: formas, flechas que siguen unidas, trazo libre, texto, notas adhesivas, marcos e imágenes. Ponla dentro de una nota o guárdala como archivo `.excalidraw`, que excalidraw.com abre directamente. Haz zoom pellizcando en el trackpad; una pizarra con 10.000 formas sigue fluida.

### Organiza en carpetas de verdad

La barra lateral agrupa tus carpetas de primer nivel; al abrir una, su página muestra las subcarpetas como pilas de sus páginas y la vista de lista ordena por cualquier columna. Añade cualquier carpeta del ordenador con **Añadir carpeta** y se usa donde está. Mantén una nota sobre una carpeta y se abrirá sola; las carpetas pueden ir dentro de otras carpetas, las páginas y carpetas pasan de una carpeta de primer nivel a otra, y cada movimiento se puede deshacer. Fija notas arriba en la barra lateral, busca en todos los títulos y líneas desde el icono de búsqueda o con `⌘ J`, y busca y reemplaza dentro de una nota, también con expresiones regulares. Las notas eliminadas esperan en la papelera los días que elijas. Un archivo Markdown abierto por separado se edita en su propia ventana, donde está.

### Trae tus notas

Importar desde otra app… (en el menú Archivo) busca en el ordenador tus bibliotecas de Obsidian, Logseq, iA Writer y Typora y tus espacios de trabajo de SiYuan, y los copia sin tocar los originales. Los `[[enlaces wiki]]` de Obsidian siguen funcionando: haz clic en uno para abrir la nota a la que apunta. Más adelante, arrastra archivos y carpetas Markdown a la página de una carpeta o directamente a una carpeta de la barra lateral. Las notas vuelven a salir como Markdown o PDF, o directas a la impresora.

### Y además

- **Historial de versiones**: cada nota guarda instantáneas al guardarse (20 por defecto, hasta 30). Abre una para ver en su sitio qué cambió, restáurala con un clic o ponle nombre.
- **Notas rápidas**: en macOS, un atajo global (`⌥ Espacio` por defecto) abre una pequeña ventana de nota sobre cualquier app.
- **Tu aspecto**: cuatro estilos integrados —Craft, Feishu, Notion y Obsidian—, cada uno con variante oscura, o tu propio CSS ([docs/THEMES.md](docs/THEMES.md)). Elige la fuente de la interfaz y la de los documentos.
- **Tus teclas**: pulsa `⌘ /` para ver todos los atajos y reasignar o borrar cualquiera. En Windows y Linux, Ctrl sustituye a ⌘ y Alt a ⌥.
- **Línea de comandos y agentes**: la herramienta `quiet`, incluida en la app, permite que agentes de IA como Claude Code o Codex lean y editen tu biblioteca con el mismo motor que la app. Ajustes › Agentes te da una línea para pegarle a tu agente, que se instala solo; en macOS instala la herramienta con un clic. Más detalles en el [README en inglés](README.md#work-with-agents).
- **Tu idioma**: inglés, chino simplificado, chino tradicional, japonés, coreano, español, francés, árabe y turco. El árabe une sus letras y se escribe de derecha a izquierda.
- **Limpieza**: Ajustes › Biblioteca encuentra las imágenes y archivos que ya no usa ninguna nota y los retira cuando lo confirmas.
- **Actualizaciones**: las versiones nuevas se instalan desde la propia app tras verificar su firma. Las comprobaciones automáticas se pueden desactivar.

## Hoja de ruta

- [x] Documentos enriquecidos: encabezados, listas, avisos destacados, tablas, columnas, código, fórmulas, imágenes y archivos
- [x] Archivos Markdown, abiertos y editados donde están
- [x] Pizarras: diagramas y bocetos a mano alzada, dentro de las notas o por separado
- [x] Abre cualquier carpeta donde está, una junto a otra en la barra lateral
- [x] Importa desde Obsidian, Logseq, SiYuan, Typora, iA Writer y cualquier carpeta de Markdown
- [x] Modos de escritura: concentración, máquina de escribir y enfoque de párrafo
- [x] Temas, modo oscuro y nueve idiomas
- [x] Una CLI `quiet` y una skill para agentes de IA
- [ ] Bases de datos (en curso)
- [ ] Diagramas Mermaid (en curso)
- [ ] Móviles: iPhone, iPad y Android (en curso)
- [ ] Sincronización entre dispositivos (en curso)
- [ ] Propiedades de documento
- [ ] Recortes web

## Descarga

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="Descargar para macOS"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="Descargar para Windows"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="Descargar para Linux"></a>
</p>

| Plataforma | Paquete | Requisitos |
|---|---|---|
| **macOS** (Apple Silicon) | [quiet-md-macos-arm64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 o posterior |
| **Windows** (x64) | [quiet-md-windows-x64-setup.exe](https://github.com/10166/quiet-md/releases/latest) | Windows 10 versión 1809 o posterior |
| **Linux** (x86_64, experimental) | [quiet-md-x86_64.AppImage](https://github.com/10166/quiet-md/releases/latest) | glibc 2.35 o posterior (Ubuntu 22.04 o más reciente) |
| **macOS** (Intel) | [quiet-md-macos-x86_64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 o posterior |

- **macOS**: abre el `.dmg`, arrastra Quiet al acceso directo de Aplicaciones que hay al lado y ábrela desde Aplicaciones. La app y la imagen de disco están firmadas y notarizadas por Apple. El `.zip` de la página de Releases contiene la misma app; es lo que descargan las actualizaciones integradas.
- **Windows**: ejecuta el instalador. Por defecto se instala solo para el usuario actual, y desinstalarla nunca borra tus notas. Si aparece SmartScreen en el primer arranque, haz clic en **Más información → Ejecutar de todas formas**.
- **Linux** (experimental): `chmod +x quiet-md-*.AppImage` y ejecútala; sin FUSE, añade `--appimage-extract-and-run`. La AppImage admite actualizaciones desde la app a partir de la 0.1.10; las versiones de Linux anteriores necesitan una instalación manual una sola vez. Por ahora solo se ha probado a mano en Omarchy con Wayland; consulta las [notas para Linux](CONTRIBUTING.md#linux-experimental).

También puedes descargarla desde [quiet.md](https://quiet.md/?lang=en). Todas las versiones y sus sumas SHA-256 están en [GitHub Releases](https://github.com/10166/quiet-md/releases).

En el primer arranque, Quiet abre directamente una carpeta **Quiet Notes** en tus Documentos (o la carpeta `Quiet.md` que creó una versión anterior) con la guía **Getting started**: un recorrido de diez minutos por las funciones principales. Nunca sobrescribe las notas que ya tengas. Añade otras carpetas o trae notas de otras apps cuando quieras, desde el menú Archivo.

## Rendimiento

Tiempo de procesamiento por fotograma a lo largo de 100 operaciones seguidas en un documento mixto de **1 millón de caracteres** y 549 capítulos:

| Operación | P50 | P95 |
|---|---:|---:|
| ⌨️ Escribir | **5.06 ms** | 5.78 ms |
| ⌫ Retroceso | **4.99 ms** | 5.55 ms |
| 🖱️ Desplazarse | **2.08 ms** | 4.14 ms |

Una pantalla de 120 Hz da 8.3 ms a cada fotograma. Incluso en el P95 de un documento de un millón de caracteres sobra margen.

| | |
|---|---|
| Descarga para macOS | ~18 MB |
| Instalador para Windows | ~14 MB |
| En ejecución | Sin WebView, sin Electron, sin servicios en segundo plano |

<sub>Apple M5 Pro / 48 GiB, macOS 26.5, compilación release. Metodología y scripts para reproducirlo: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).</sub>

## Colaboradores

Gracias a todas las personas que han ayudado a construir Quiet. Los issues y pull requests son bienvenidos: cómo compilar, probar y las convenciones de código están en [CONTRIBUTING.md](CONTRIBUTING.md).

[![Colaboradores](https://raw.githubusercontent.com/10166/quiet-md/contributors-assets/docs/images/contributors.svg?v=1)](https://github.com/10166/quiet-md/graphs/contributors)

## Comunidad

Si usas WeChat, escanea el código de abajo para unirte a nuestro grupo de usuarios. Pronto abriremos también un servidor de Discord.

<img src="docs/images/wechat-group.webp" alt="Grupo de usuarios de WeChat" width="200">

## Novedades recientes

- **0.2.1** (1 dic): la app pasa a llamarse Quiet, las bibliotecas grandes usan mucha menos memoria y van más fluidas, y llegan muchas correcciones de lo que se reportó tras la 0.2.0.
  - **Ahora se llama Quiet**: Quiet.app en macOS; quiet.md es el sitio web. La actualización desde la app sustituye la antigua quiet.md.app por Quiet.app y mueve la copia antigua a la Papelera; en Windows los accesos directos cambian de nombre y la carpeta de instalación se mantiene. Las bibliotecas, los ajustes y la línea de comandos `quiet` no cambian.
  - **Más ligera y fluida**: una biblioteca de 15.000 notas en dos ventanas ocupa unos 330 MB en lugar de unos 935 MB. La CPU ya no se queda ocupada en reposo, la página de una carpeta dibuja solo las filas visibles, y pasar el cursor sobre tarjetas de carpeta, abrir páginas, cambiar de ventana y abrir bases de datos grandes es más rápido.
  - **Edición**: arrastra desde el margen izquierdo o derecho de la página para seleccionar varios bloques; mantén ⌘ y desplaza, o pellizca en el trackpad, para ampliar el texto de la nota (Ctrl+rueda en Windows y Linux); el menú `/` filtra mientras el método de entrada aún está componiendo y entiende pinyin, así que `/biao` encuentra 表格 (Tabla).
  - **Copiar y pegar**: lo copiado lleva formato en las tres plataformas, para Feishu, Word y navegadores; una imagen copiada sola se pega directamente en los campos de chat de Doubao, WorkBuddy, WeChat y Feishu.
  - **Markdown**: las notas al pie y los avisos como `> [!tip]` se muestran y se guardan tal como estaban; se ven las imágenes de Obsidian con `|ancho`; los anchos de columna de una tabla Markdown se conservan al reabrirla; los archivos al estilo de Obsidian ya no ganan líneas en blanco.
  - **Carpetas y barra lateral**: los elementos Fijados y las carpetas de nivel superior se reordenan arrastrando; los títulos se ordenan como en el Finder ("Capítulo 2" antes que "Capítulo 10"); abrir un elemento ya no reordena la lista; aparecen las carpetas creadas o vaciadas en el Finder; las carpetas tienen Abrir en una ventana nueva.
  - **Seguridad**: los enlaces se abren solo en un navegador, el correo o VS Code; los adjuntos de tabla se abren solo si son archivos de la biblioteca, y los ejecutables (apps, scripts, instaladores) se muestran en el gestor de archivos.
  - **Otras correcciones**: se guarda una versión antes de que otro programa reescriba un documento (#488); vaciar el texto mientras un método de entrada está componiendo ya no provoca un cierre (#505); una tabla sin ancho ajustado ocupa el ancho del texto (#485).
- **0.2.0** (28 nov): las carpetas pasan a ser el nivel superior, sin página de Inicio aparte; un único sistema de diseño basado en shadcn/ui; bases de datos para todos; modos de escritura Concentración, Máquina de escribir y Enfoque de párrafo; la línea de comandos `quiet` para agentes de IA; un modo oscuro más legible; las bibliotecas se actualizan a FORMAT 6.
- **0.1.18** (24 nov): varias carpetas abiertas a la vez en la barra lateral, cada una en su propia sección con su papelera, su historial de versiones y su tema del documento, y con opción de renombrarla o quitarla. Una nota puede tener subpáginas, que se mueven y se renombran con ella. Menús contextuales para el texto, el cursor y las celdas de las tablas. Los bloques de código Mermaid muestran su diagrama (macOS y Windows), con un interruptor para volver al código. Los enlaces relativos a archivos se abren, y no se rompen cuando el archivo se mueve. El texto seleccionado se convierte en una ecuación en línea. Los marcadores Markdown a ancho completo escritos con un método de entrada en chino funcionan igual, y un ajuste opcional añade espacios entre el chino y el inglés. Un resultado de búsqueda encontrado en el texto abre la nota y la lleva hasta la coincidencia. Tamaño del texto, colores de títulos, negrita y cursiva en los temas, guías de sangría en el árbol de carpetas e interfaz en chino tradicional. Buscar y reemplazar con expresiones regulares. Los `[[enlaces wiki]]` de Obsidian abren la nota a la que apuntan. Interfaz en turco, y el árabe se muestra de derecha a izquierda. Elige la fuente de la interfaz y la de los documentos, y retira las imágenes y archivos que ninguna nota usa. La búsqueda sigue el ritmo en bibliotecas grandes y borrar muchas notas es más rápido. Un ajuste para que Retroceso vuelva al título; en Windows y Linux, Copiar como Markdown pasa a ser Ctrl+Shift+M. Las tablas de datos tienen historial de versiones y se pueden crear desde archivos CSV; al escribir sobre una celda seleccionada se reemplaza su contenido, y en Windows una celda abierta con un clic ya acepta lo que escribes. Las preferencias y los atajos se guardan ahora en cada equipo y dejan de sincronizarse entre dispositivos; los temas personalizados se siguen sincronizando. Corregido un cierre inesperado al escribir un espacio tras otro de ancho completo o sin salto de línea, cuando eso activaba un enlace automático.
- **0.1.17** (20 nov): comentarios y los demás campos de varias líneas. Los comentarios largos, las respuestas y el editor de fórmulas se desplazan dentro de su propio espacio, mantienen el cursor a la vista y se recortan con limpieza en lugar de tapar los botones de abajo; en pantallas anchas, las listas largas de respuestas se desplazan por separado.
- **0.1.16** (20 nov): Ajustes › AI activa un servidor MCP que escucha solo en este equipo, para que un agente de IA busque en tus notas y las edite bloque a bloque. Cada edición guarda antes una versión, y ⌘Z la deshace. La sincronización en la nube usa por defecto el nombre del equipo como nombre del dispositivo.
- **0.1.15** (20 nov): comentarios sobre el texto seleccionado (⌘⌥M) o sobre un bloque entero, con respuestas y estado de resuelto; en pantallas anchas, tarjetas flotantes junto a su párrafo, y en las estrechas, un panel que se desliza. Las imágenes SVG se muestran como vectores nítidos, tanto locales como remotas o insertadas, en el visor, en las tarjetas de Inicio y en las pizarras; los bloques de código SVG tienen vista previa en vivo y pueden mostrar el código.
- **0.1.14** (20 nov): tablas de datos, independientes o incrustadas en una nota, con fórmulas, filtros, agrupación, vínculos e importación y exportación CSV. Carpetas locales abiertas en su sitio. Sincronización en la nube con servidor propio, cola sin conexión, fusión de tres vías por bloques y cifrado de extremo a extremo opcional; intervalos de sincronización en reposo, uso de almacenamiento y un portal de administración renovado. Las actualizaciones de la app llegan ahora desde las versiones de este proyecto en GitHub (10166/quiet-md).
- **0.1.13** (17 nov): pizarras, portadas de Excalidraw, como bloque en una nota o como archivo `.excalidraw`, fluidas incluso con 10.000 formas. Historial de versiones en cada nota (… › Historial de versiones). Interfaz en francés y árabe. Copiar como Markdown, copiar la ruta de un archivo y cambiar la carpeta de la biblioteca en Ajustes. Las imágenes pegadas desde la web se guardan en la biblioteca. Menos memoria en páginas con muchas imágenes y desplazamiento más fluido en la barra lateral.
- **0.1.12** (14 nov): arrastra archivos desde el Finder, o desde Archivos de este ordenador, directamente a una carpeta de la barra lateral o entre filas; toda la página se ilumina como zona para soltar. Tarjetas de Inicio con esquinas continuas, el menú Abrir en el Finder, rutas que empiezan en Mis documentos, un ancho mínimo de ventana que deja sitio a la nota y una barra lateral opaca en pantalla completa. Corrige un bloqueo al crear un documento dentro de una carpeta.
- **0.1.11** (13 nov): la biblioteca pasa a ser carpetas reales, con archivos nombrados por su título; las bibliotecas anteriores se trasladan solas, con copia de seguridad. Un nuevo primer arranque para elegir idioma, ubicación de la biblioteca y atajo de notas rápidas, e importar notas de Obsidian y otras apps de Markdown. Interfaz en japonés, español y coreano; fórmulas en bloque en Markdown; los documentos se abren donde los dejaste; arranque más rápido y menos memoria.
- **0.1.10** (10 nov): elige el tipo de documento en el menú **Nuevo**, desplaza las tablas anchas en horizontal, conserva la alineación de columnas de Markdown y mantén visible el cursor en los campos largos.
- **0.1.9** (8 nov): corrige Cmd+Q en macOS, los botones de ventana que no respondían en Windows y la selección de texto oculta por los colores de resaltado.
- **0.1.8** (9 nov): edita archivos Markdown locales en su sitio, importa carpetas conservando los `.md` y organiza las notas en carpetas anidadas arrastrando, con deshacer. Menos memoria para imágenes y vistas previas, cambio de tamaño de tablas más estable y menús pulidos. El primer arranque elige un idioma del sistema compatible. Paquete AppImage experimental para Linux.
- **0.1.7** (6 nov): guardado en varias ventanas, recuperación de conflictos y escritura en disco más seguros; acceso a archivos restringido al exportar; las exportaciones a Markdown conservan los adjuntos en línea. Corregido el borrado de texto al escribir chino con Weasel en Windows.
- **0.1.6** (6 nov): cambio de ventana y escritura más fluidos, tablas más anchas, guardado periódico mientras escribes sin parar y Option+Espacio para notas rápidas desde cualquier lugar en macOS. Windows añade pegar imágenes, exportar a PDF e imprimir, y corrige el borrado por palabras.
- **0.1.5** (5 nov): la app pasa a llamarse Quiet.md; tu biblioteca y tus notas siguen donde estaban.
  - Gestiona varios documentos a la vez desde **Inicio**: duplícalos, muévelos o elimínalos juntos.
  - Vacía la papelera de una vez; las flechas recorren los iconos del menú de inserción; eliminar todos los documentos ya no crea uno vacío.
  - Tras actualizar desde la app, la barra lateral muestra una vez qué ha cambiado en la nueva versión.
  - Windows: los atajos y la guía integrada indican Ctrl / Alt, y si el arranque falla se explica el motivo y se deja un registro.
- **0.1.4** (5 nov):
  - Actualizaciones desde la app: cuando sale una versión nueva aparece el botón **Actualizar** en la parte superior de la barra lateral. La descarga se verifica con su firma y un reinicio termina la instalación; antes se guardan los documentos abiertos. La búsqueda automática se puede desactivar en **Ajustes › General**. Solo descarga un manifiesto de versión y no envía ningún dato. Las versiones 0.1.3 y anteriores necesitan descargar la 0.1.4 a mano una vez.
  - Modo oscuro: elige Sistema, Claro u Oscuro en **Ajustes › Apariencia**. Los temas integrados y los personalizados tienen aspecto oscuro; la exportación y la impresión siguen en claro.
- **0.1.3** (4 nov): el texto de la barra lateral vuelve a leerse bien cuando macOS está en modo oscuro.
- **0.1.2** (4 nov): los menús y atajos estándar de macOS (Ocultar, Minimizar, Zoom, Pantalla completa); al hacer clic en el icono del Dock se vuelve a abrir una ventana después de cerrar la última. Corregidos algunos caracteres chinos que se mostraban con glifos incorrectos.
- **0.1.1** (3 nov): primera versión para Windows x64, instalada por usuario y que conserva tus notas al desinstalar. Pulidas la interfaz en chino e inglés y la guía integrada.

Las notas completas de cada versión están en [Releases](https://github.com/10166/quiet-md/releases).

## Licencia

El código se publica bajo la licencia [MIT](LICENSE). El código, las fuentes y los recursos de terceros se enumeran en [THIRD_PARTY.md](THIRD_PARTY.md).

Lo siguiente no está cubierto por la licencia MIT y debe sustituirse en los forks:

- Los iconos de Nucleo de `assets/icons/` (82) y `assets/editor-icons/` (24) están bajo una licencia comercial de Nucleo. No los extraigas ni los redistribuyas por separado.
- El nombre “Quiet” y el icono de la app.

## Star History

<a href="https://www.star-history.com/#10166/quiet-md&type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=10166/quiet-md&type=date&theme=dark" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=10166/quiet-md&type=date" />
  </picture>
</a>
