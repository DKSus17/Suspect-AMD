# Guía de la edición AMD

[English](GUIDE.md) · [Qué es, qué necesita y cómo se instala](../LEEME.md)

Esta edición todavía no se ha probado en una tarjeta AMD. Cuando esta guía dice lo que hace el programa, es lo que dice su
código.

## Antes del primer arranque

1. Instala el juego en el disco que quieras, mejor si es rápido.
2. En **Ajustes > Carpeta del juego** elige la que contiene `game_scarlett_master.exe`.
3. En **Biblioteca > Versiones** pulsa **Descargar motor**, o **Añadir ZIP local** si te han pasado el motor en un ZIP.
4. En **Rendimiento** elige qué va primero (equilibrio, calidad de imagen o fotogramas por segundo) y pulsa **Optimizar mi PC**.
   Se guía por tu tarjeta y tu pantalla: es un punto de partida, no una medición.
5. Pulsa **Jugar**. El motor crea los shaders antes de abrir el juego. La primera vez tarda mucho, media hora o más en algunos
   PC, y después ya no.

En **Jugar** se ve si falta algo. Esto impide arrancar: no tener una Radeon RDNA 2 o posterior (de la RX 6000 en adelante),
no tener motor, que falte la carpeta o un archivo del juego, o que el juego ya esté abierto. Lo demás son avisos y decides tú.

## Teclas

| Tecla | Qué hace |
| --- | --- |
| **F9** | Monitor de rendimiento: compacto, completo y apagado |
| **F10** | Ajustes dentro del juego: gráficos, pantalla, controles, teclas y avanzado |
| **Insert** | SUSPECT Menu, solo para el modo historia. En el mando, RB y cruceta izquierda |
| **Alt+Intro** | Pantalla completa o ventana |

F9 y F10 están en español e inglés, y usan el idioma del launcher. Si una opción espera al próximo arranque, lo dice.

## La imagen y los FPS

Están en **Gráficos > AMD Radeon** en el launcher, y en la primera pestaña de **F10** en el juego.

- **Escalador**: desactivado, FSR o XeSS. Al principio está puesto FSR. FSR 4 es para las RX 9000 y las demás usan FSR 3.1.
- **Generación de fotogramas**: FSR crea una imagen entre cada dos del juego. Añade retraso y necesita partir de unos FPS
  buenos. F9 distingue los fotogramas del juego de los creados.
- **Anti-Lag 2**: el driver de AMD acorta el retraso entre tu mano y la imagen. Está activado desde el principio. Necesita AMD
  Software 24 o posterior y se detiene mientras funciona la generación de fotogramas.
- **Trazado de rayos**: desactivado, ligero o completo. Es lo que más cuesta: prueba antes el ligero.

Cambia una sola cosa cada vez. **Rendimiento > Benchmarks** compara dos ajustes con la misma ruta.

## Partidas

**Biblioteca > Partidas** hace copias, las recupera y trae partidas de otra carpeta. Además, el launcher hace una copia después de
cada sesión. **Biblioteca > Almacenamiento > Copias de seguridad** hace un ZIP en `Documentos\VIctory Suspect AMD Backups`, que
se queda ahí aunque quites el programa.

## Mods

- **SUSPECT Menu** viene con el launcher. Lo que cambies con él se queda en tu partida: haz antes una copia. Si el juego hace algo
  raro, apágalo primero en **Mods** y vuelve a arrancar.
- **Tus mods** se añaden en **Mods**, y puedes apagar cada uno.
- Los demás mods que salen ahí son descargas opcionales de sus autores. La excepción es Spotify Radio: su instalador lo hemos
  hecho nosotros, no su autor, y no tiene firma. El launcher lo monta con la descarga del autor y una parte propia. Cambia
  archivos del juego, así que úsalo en una copia aparte.

## Si algo falla

| Qué pasa | Qué hacer |
| --- | --- |
| El primer arranque parece atascado | Déjalo: está creando los shaders. |
| Dice que falta `vcruntime140.dll` o `msvcp140.dll` | Instala los [archivos de Visual C++ de Microsoft](https://aka.ms/vs/17/release/vc_redist.x64.exe) y vuelve a abrir el launcher. |
| Dice que no hay ninguna Radeon y tienes una | Instala otra vez AMD Software desde [la página de AMD](https://www.amd.com/en/support/download/drivers.html) y reinicia el PC. |
| Se cierra después de cambiar un ajuste | **Herramientas > Diagnóstico > Ajustes avanzados > Recuperar ajustes estables**. El motor los guarda tras cinco minutos de juego sin cambios. |
| La última sesión terminó mal | En **Jugar**, pulsa **Arrancar una vez con ajustes suaves**. Baja los gráficos y no carga mods, solo esa vez. |
| Hay tirones, o se cierra por falta de memoria | Cierra el navegador y otros programas. **Herramientas > Mi PC** dice cuánta queda libre, y ahí está el archivo de paginación. |
| Va a pocos FPS | Activa FSR, baja el trazado de rayos y baja las texturas si F9 muestra llena la memoria de la tarjeta. |
| Algo se ve mal | Apaga la generación de fotogramas, después el trazado de rayos y después los mods, de uno en uno, y dinos cuál era. |

Si sigue pasando, usa **Herramientas > Diagnóstico > Crear informe** y envíanos el ZIP con tu tarjeta, tu versión de AMD Software y
la versión del motor. Los registros están en **Ver registros**.

## Preguntas

**¿Puedo tener también la edición NVIDIA?** Sí. Cada una tiene su carpeta, sus ajustes, sus partidas y sus copias. No mezcles sus
archivos: el motor de una no sirve para la otra. No juegues con las dos a la vez: dos juegos abiertos necesitan mucha más memoria.

**¿Funciona con la gráfica integrada del procesador?** Si es RDNA 2 o posterior (por ejemplo, Radeon 680M, 780M u 890M), el launcher
te avisa y te deja probar, aunque el motor está hecho para tarjetas. Con una anterior no arranca el juego. Tampoco lo arranca en
un PC con una tarjeta NVIDIA y sin tarjeta Radeon: ese PC es para la edición NVIDIA.

**¿Funciona en Linux?** Esta edición, no. El cliente de Linux que hay en el código sigue siendo el de la edición NVIDIA.

**¿Cambia los archivos del juego?** El motor, no. Algunos mods sí, y lo dicen antes de empezar.
