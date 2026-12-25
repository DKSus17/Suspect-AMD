<p align="center"><img src="docs/media/banner.png" width="100%" alt="VIctory Suspect · AMD Edition"></p>

# VIctory Suspect, edición AMD

<p align="center"><strong>VIctory Suspect v1.0.0 BETA · AMD Edition</strong><br>
Windows x64 &nbsp; · &nbsp; Juego 1.0.2.1 &nbsp; · &nbsp; AMD Radeon</p>

<p align="center">
  <a href="https://github.com/DKSus17/Suspect-AMD/releases/latest"><img src="https://img.shields.io/github/v/release/DKSus17/Suspect-AMD?label=release&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="Última versión"></a>
  <a href="https://github.com/DKSus17/Suspect-AMD/releases"><img src="https://img.shields.io/github/downloads/DKSus17/Suspect-AMD/total?label=descargas&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="Descargas"></a>
  <a href="https://github.com/DKSus17/Suspect-AMD"><img src="https://img.shields.io/github/stars/DKSus17/Suspect-AMD?label=estrellas&amp;labelColor=161D25&amp;color=FF2036&amp;style=flat" alt="Estrellas en GitHub"></a>
</p>

<p align="center"><a href="README.md">English</a> &nbsp; · &nbsp; <a href="https://dksus17.github.io/Suspect-AMD/">Web oficial</a> &nbsp; · &nbsp; <a href="#instalar">Instalar</a> &nbsp; · &nbsp; <a href="docs/GUIA.md">Guía</a> &nbsp; · &nbsp; <a href="CHANGELOG.md">Cambios</a> &nbsp; · &nbsp; <a href="#licencia-y-créditos">Créditos</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect">Edición NVIDIA</a></p>

<p align="center"><strong><a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-Launcher.exe">Launcher para Windows</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-Engine-1.0.0-beta.zip">ZIP del motor</a></strong><br>
<a href="https://github.com/DKSus17/Suspect-AMD/releases/tag/v1.0.0-beta">Notas de la versión</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-v1.0.0-beta-source.zip">ZIP del código</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/VIctory-Suspect-v1.0.0-beta-licenses.zip">Licencias</a> &nbsp; · &nbsp; <a href="https://github.com/DKSus17/Suspect-AMD/releases/download/v1.0.0-beta/SHA256SUMS.txt">SHA-256</a></p>

<p align="center">
  <a href="https://fluxer.gg/yH120KAu"><img src="docs/buttons/fluxer.svg" alt="Fluxer"></a><br>
  <a href="https://x.com/DKSuspect"><img src="docs/buttons/x.svg" alt="X · @DKSuspect"></a>
  <a href="https://www.tiktok.com/@dksuspect"><img src="docs/buttons/tiktok.svg" alt="TikTok · @dksuspect"></a>
</p>

Un motor y un launcher para Windows que ejecutan tu propia copia del juego en una tarjeta AMD Radeon. El motor es una capa de
compatibilidad con Direct3D 12 escrita en Rust. Gratis y de código abierto, GPL-3.0. No incluye archivos del juego.

> [!WARNING]
> **Es nueva y todavía no se ha probado en ninguna tarjeta AMD.** No tenemos una Radeon para probarla: lo que se cuenta aquí
> sale del código y de las pruebas automáticas. Puede que no arranque o que la imagen se vea mal. Si la pruebas, cuéntanos
> cómo te ha ido.

**Descargas:** solo son nuestras las de la [página de versiones](https://github.com/DKSus17/Suspect-AMD/releases) de este repositorio.

Esta edición es solo para AMD. Las tarjetas NVIDIA tienen la suya, con otro launcher, otro motor y otro repositorio. No
comparten archivos ni ajustes, y puedes tener las dos en el mismo PC.

## Qué necesitas

| | |
| --- | --- |
| **Tarjeta** | AMD Radeon RX 6000, RX 7000 o RX 9000, con Direct3D 12 y mesh shaders. Con una Radeon anterior, o sin Radeon, el launcher no arranca el juego. Con la gráfica integrada del procesador solo avisa si es RDNA 2 o posterior (por ejemplo, Radeon 680M, 780M u 890M) y el PC no tiene una tarjeta NVIDIA; si no, tampoco lo arranca. |
| **Driver** | Se recomienda AMD Software (Adrenalin) 26.12.1 o posterior. Con uno anterior, el launcher avisa y te deja jugar. |
| **Procesador** | De 64 bits y con AVX2. |
| **Windows** | Windows 10 u 11 de 64 bits, con los [archivos de Visual C++ de Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe) y WebView2, que Windows 11 ya trae. |
| **Memoria** | El juego ocupa unos 18 GB entre la RAM y el archivo de paginación. El launcher avisa si hay menos libres, o si quedan menos de 6 GB de RAM. |
| **Disco** | 10 GB libres para la caché de shaders, aparte del juego. |
| **Juego** | Tu propia copia, con `game_scarlett_master.exe` en su carpeta. El motor conoce la versión 1.0.2.1; con otra, el launcher avisa. |

## Qué tiene

- Escalado y generación de fotogramas con **FSR**. Por sí solo elige FSR 4 en las RX 9000 y FSR 3.1 en las demás. También puedes elegir **XeSS**.
- **Anti-Lag 2**, activado desde el principio. Se detiene mientras funciona la generación de fotogramas.
- Trazado de rayos (desactivado, ligero o completo), HDR, nitidez y pantallas ultrapanorámicas.
- **F9**, el monitor de rendimiento, y **F10**, el menú de ajustes dentro del juego, los dos en español e inglés.
- **Partidas**: copias que haces y recuperas tú, y una automática después de cada sesión.
- **Logros**, guardados en tu PC.
- **Mods**: los tuyos y SUSPECT Menu, solo para el modo historia. Viene con el launcher, está activado desde el principio y se abre con Insert. Puedes apagarlo en Mods.
- Un launcher en español e inglés, y en otros idiomas con traducción automática.

## El launcher

<p align="center"><img src="docs/media/v1.0.0-beta/play.jpg" width="100%" alt="El launcher, página Jugar"></p>

| Gráficos | Rendimiento |
| --- | --- |
| ![Gráficos](docs/media/v1.0.0-beta/graphics.jpg) | ![Rendimiento](docs/media/v1.0.0-beta/performance.jpg) |
| **Mods** | **Partidas** |
| ![Mods](docs/media/v1.0.0-beta/mods.jpg) | ![Partidas](docs/media/v1.0.0-beta/saves.jpg) |

Las capturas llevan datos de ejemplo: la tarjeta, las fechas y los FPS que salen no son mediciones.

## Instalar

1. Pon `VIctory-Suspect-Launcher.exe` y `VIctory-Suspect-Engine-<versión>.zip` en la misma carpeta. No descomprimas ese ZIP.
2. Abre el launcher. No está firmado, así que Windows puede mostrar un aviso azul: **Más información > Ejecutar de todas formas**.
3. **Ajustes > Carpeta del juego**: elige la que contiene `game_scarlett_master.exe`.
4. **Biblioteca > Versiones > Descargar motor**. Si el ZIP está junto al launcher, usa ese y no descarga nada. El motor queda **En uso**.
5. **Rendimiento > Optimizar mi PC** elige los ajustes para tu tarjeta y tu pantalla.
6. **Jugar**. En el primer arranque se crean los shaders y puede tardar mucho. No lo cierres.

En la [guía](docs/GUIA.md) están las teclas, las opciones y qué hacer si algo falla.

## Quitar

1. Si quieres conservar tus partidas, ve antes a **Biblioteca > Almacenamiento > Copias de seguridad > Hacer una copia**. La copia se guarda en `Documentos\VIctory Suspect AMD Backups`.
2. Cierra el juego y el launcher.
3. Borra `%LOCALAPPDATA%\VIctorySuspectAMD`, `%LOCALAPPDATA%\com.suspect.victory.amd.launcher`, el launcher y sus accesos directos.

La edición NVIDIA guarda sus cosas en carpetas que no llevan `AMD` en el nombre (`VIctorySuspect` y
`com.suspect.victory.launcher`). Si también la tienes, no las toques.

## Avisar de un fallo

Dinos qué tarjeta tienes, qué versión de AMD Software, qué versión del motor y qué estabas haciendo, y añade el ZIP que hace
**Herramientas > Diagnóstico > Crear informe**. El launcher quita de él tu nombre de usuario, el del equipo y tus carpetas, y no
envía nada por su cuenta. Puedes escribirnos en [Fluxer](https://fluxer.gg/yH120KAu).

## Compilar

Con PowerShell 7, Git, Visual Studio 2022 Build Tools (C++), el SDK de Windows 10.0.26100 y Rust, desde una copia limpia:

```powershell
pwsh -File scripts\build-engine.ps1
pwsh -File scripts\build-launcher.ps1
```

El resultado queda en `build\engine` y `dist\launcher`. El resto está en [Building](docs/BUILDING.md), en inglés: el paquete
del motor, las pruebas y cómo compilar desde un ZIP del código fuente.

| Carpeta | Qué es |
| --- | --- |
| `engine` | El motor (Rust) |
| `launcher` | El launcher (Tauri 2) y su ventana (`launcher/ui`) |
| `shared`, `vise` | SUSPECT Menu y lo que se ha cambiado en él |
| `scripts` | Compilar, comprobar y empaquetar |
| `mantenimiento` | Herramientas de quien cuida este repositorio |
| `launcher-linux`, `launcher/linux` | El cliente de Linux. Aún no está convertido a AMD y no forma parte de esta edición |

## Licencia y créditos

[GPL-3.0](LICENSE) o posterior. Esta edición existe gracias al trabajo libre de otras personas:

- **El motor** es una versión modificada de [vodka-rdna](https://git.gtahub.st/VGLALALA/vodka-rdna) v1.5.0-pre.3, de **VGLALALA**, que parte de **VODKA**, de **skuza-oss** y sus colaboradores.
- **Dentro lleva trabajo** de los colaboradores de larpcity/larp, iceboerg00 (larp-amd), Marvisak (VIctory), OceanDrive, GIMZZY, DropItLikeItsHot, MiniXS, Boxon, recompdev (Tequila), Community Enhanced larp y outcome (VI-Ultrawide).
- **Los ajustes, los textos y el empaquetado** vienen de [larp-more-better](https://github.com/larp-more-better/larp-more-better) v0.8.1 y sus autores, que parte de larp-frontier, de **CuddlyBlanket**.
- **El launcher** es una versión modificada del de VIctory Bogdy V2.5.0, con partes del de larp-more-better.
- **SUSPECT Menu** es una versión modificada de [VISE](https://github.com/letilav0/VISE) 0.9.5, de **letilav0**, con ViceHook de Ethan Aldrich, Dear ImGui de Omar Cornut y trabajo de ACDevkit y Ahmet Dedeler.
- **Bibliotecas**: AMD FidelityFX SDK, Intel XeSS, Microsoft DirectX Agility SDK, SDL y otras, cada una con su licencia.

Las listas completas, con todos los autores y licencias, están en los avisos del [motor](engine/NOTICE.md) y del
[launcher](launcher/NOTICE.md), y en [`engine/docs/upstream`](engine/docs/upstream). Si tu trabajo está aquí y tu nombre no, dínoslo.

No tiene relación con AMD, ni con quienes hacen o publican el juego, ni con Microsoft. Radeon, FSR y Anti-Lag son nombres de
AMD. Necesitas tu propia copia del juego.
