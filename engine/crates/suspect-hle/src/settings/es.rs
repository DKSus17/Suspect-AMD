//! The F10 menu in Spanish ([`super::lang`] says when). The words are the
//! launcher's for the same options.

/// A setting's `(label, about)` by its key.
pub(super) fn setting(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        // Graphics.
        "upscaler" => ("Escalado",
            "Qué escala la imagen: AMD FSR (FSR 4 en las tarjetas AMD que lo tienen y FSR 3.1 en las demás) o Intel XeSS. \
             El del juego la dibuja a dos tercios de la resolución de salida."),
        "upscaler_mode" => ("Calidad del escalado",
            "Resolución a la que dibuja el juego antes de escalar: Nativo, el 100% de cada lado (solo Series X, y lo que \
             más VRAM usa); Ultra calidad, 77%; Calidad, 67%; Equilibrado, 58%; Rendimiento, 50%; Ultra rendimiento, 33%."),
        "fsr_version" => ("Versión de FSR",
            "Qué FSR de AMD escala la imagen. Por defecto, FSR 4 en las RX 9000 (RDNA 4) y FSR 3.1 en las demás."),
        "upscaler_sharpening" => ("Nitidez",
            "Nitidez de la imagen escalada, hasta 1.0. FSR usa su propio RCAS. El escalador del juego no lleva nitidez."),
        "upscaler_sharpener" => ("Filtro de nitidez",
            "RCAS funciona con FSR y con XeSS. CAS, solo con XeSS: FSR sigue con su propio RCAS. Cambia al momento."),
        "frame_generation" => ("Generación de fotogramas",
            "Añade fotogramas entre los del juego: 2x pone uno por cada fotograma y 4x pone tres. FSR llega a 2x; XeSS y \
             MVFG, a 4x y a un 6x experimental que carga mucho más la gráfica. Necesita el escalado con FSR o XeSS."),
        "frame_generator" => ("Generador de fotogramas",
            "FSR: 2x en cualquier tarjeta. XeSS: hasta 6x; entra al reiniciar y necesita libxess_fg.dll 1.3.1.78 y \
             libxell.dll en la carpeta xess. MVFG: el propio del motor, experimental, hasta 6x y sin archivos aparte; \
             reinicia si empezaste con FSR."),
        "anti_lag" => ("AMD Anti-Lag 2",
            "El controlador de AMD empieza cada fotograma lo más tarde posible, y lo que pulsas se ve antes. Para Radeon, \
             con Adrenalin 24 o posterior. Se pausa mientras se generan fotogramas."),
        "texture_detail" => ("Detalle de texturas",
            "Bájalo lo primero si te quedas sin VRAM. Cada paso reduce a la mitad la resolución de las texturas."),
        "draw_scale" => ("Distancia de dibujado",
            "Hasta dónde conservan su detalle los objetos y la hierba. Por debajo del 100%, el juego también oculta más \
             objetos pequeños."),
        "crowd_density" => ("Densidad de peatones",
            "Con menos peatones, la CPU trabaja menos en las zonas concurridas."),
        "traffic_density" => ("Densidad de tráfico",
            "Con menos vehículos, en marcha y aparcados, la CPU trabaja menos en las zonas concurridas."),
        "motion_blur" => ("Desenfoque de movimiento", "Desenfoca los movimientos rápidos."),
        "depth_of_field" => ("Profundidad de campo",
            "Experimental. Desactivada: nada se desenfoca por la distancia, todo queda enfocado."),
        "vignette" => ("Viñeta",
            "Experimental. Desactivada: las esquinas de la imagen no se oscurecen (la última pasada va algo más lenta)."),
        "aim_vignette" => ("Viñeta al apuntar y correr",
            "Experimental, solo con la versión 1.0.2.1 del juego. Desactivada: la imagen no se oscurece al apuntar o ir \
             rápido, y la exposición tampoco cambia entonces."),
        "dark_edges" => ("Bordes oscuros",
            "Experimental e incompleto: si salen bloques cuadrados, vuelve a activarlo. Desactivado: los bordes de la \
             pantalla no se oscurecen."),
        "heat_haze" => ("Ondas de calor",
            "Experimental. Desactivadas: el aire caliente no deforma la imagen; el cielo y la atmósfera quedan igual."),
        "rain_fix" => ("Arreglo de la lluvia",
            "Lo activas o desactivas al momento, aquí o en el launcher. Las misiones y las escenas conservan su propia lluvia."),
        // Display.
        "display_mode" => ("Modo de ventana", "Alt+Intro lo cambia mientras juegas."),
        "resolution" => ("Resolución",
            "El juego la fija una sola vez, al iniciar. Cámbiala en el launcher antes de jugar."),
        "frame_rate" => ("Límite de FPS",
            "Un límite bajo y estable puede verse más fluido que unos FPS altos que suben y bajan."),
        "gamma" => ("Gamma", "Los valores altos se ven más oscuros."),
        "hdr" => ("HDR10",
            "Salida HDR10 (BT.2020 PQ). Necesita el HDR de Windows activado en tu pantalla; si no, se usa SDR."),
        "hdr_peak_brightness" => ("Brillo máximo HDR",
            "Las luces más fuertes en HDR, en nits. Pon el brillo máximo de tu pantalla. El juego usa 1000 por defecto."),
        "hdr_brightness" => ("Brillo HDR",
            "Brillo general de la imagen en HDR. Las luces más fuertes no pasan del brillo máximo. El juego usa 50 por \
             defecto."),
        "hdr_black_level" => ("Nivel de negro HDR",
            "Lo oscuras que quedan las sombras en HDR. Un valor bajo da negros más profundos. El juego usa 50 por defecto."),
        "hdr_paper_white" => ("Brillo del HUD en HDR",
            "Brillo en HDR del HUD, de los menús del juego y de F9 y F10, en nits."),
        "first_person" => ("Vista en primera persona",
            "La vista del personaje, a pie y conduciendo. También la cambian F7 y el menú de la cámara. Solo con la \
             versión 1.0.2.1 del juego."),
        "first_person_fov" => ("FOV en primera persona",
            "Campo de visión horizontal en 16:9. El zoom sigue funcionando."),
        "panel_scale" => ("Tamaño del panel F9",
            "Tamaño del panel de rendimiento. Si es muy grande, se reduce para caber en la pantalla."),
        "panel_position" => ("Posición del panel F9", "En qué esquina de la pantalla sale el panel de rendimiento."),
        "menu_scale" => ("Tamaño del menú de ajustes", "Con un tamaño menor caben más ajustes a la vez. A resoluciones bajas no se reduce tanto, para que se pueda leer."),
        "overlay_opacity" => ("Opacidad de los paneles",
            "Con valores bajos se ve más del juego detrás de F9, F10 y los avisos. El texto no se vuelve transparente."),
        "perf_alerts" => ("Avisos de rendimiento",
            "Automático te avisa cuando la VRAM, la memoria o la compilación de shaders te bajan los FPS. Siempre muestra \
             arriba en la pantalla qué los limita. F11 los oculta."),
        // Controller.
        "swap_face_buttons" => ("Intercambiar A/B y X/Y",
            "Para mandos de Nintendo: cada botón hace lo que dice su letra, en el juego y en este menú. Las teclas no \
             cambian."),
        "left_stick_sensitivity" => ("Sensibilidad del stick izquierdo",
            "Solo mando. Por debajo del 100%, con el stick a fondo te mueves más despacio y giras menos."),
        "left_stick_curve" => ("Curva del stick izquierdo",
            "Solo mando. La cuadrática suaviza los movimientos pequeños y conserva el recorrido completo."),
        "right_stick_sensitivity" => ("Sensibilidad del stick derecho",
            "Solo mando. Por debajo del 100%, con el stick a fondo la cámara gira más despacio."),
        "right_stick_curve" => ("Curva del stick derecho",
            "Solo mando. La cuadrática suaviza los movimientos pequeños y conserva el recorrido completo."),
        // Rendering.
        "scaling_mode" => ("Escala de render del juego",
            "Resolución propia del juego, como fracción de la de salida. Con FSR o XeSS se usa la del escalado."),
        "taa" => ("Antialiasing temporal",
            "Suaviza los bordes dentados mezclando varios fotogramas. Con 0 se desactiva."),
        "motion_blur_limit" => ("Límite del desenfoque", "Lo larga que puede ser la estela del desenfoque."),
        "motion_blur_scale" => ("Fuerza del desenfoque", "Lo fuerte que es el desenfoque."),
        // Shadows and ray tracing.
        "directional_shadow_quality" => ("Sombras del sol", "Calidad de las sombras del sol."),
        "local_shadow_quality" => ("Sombras de luces cercanas", "Calidad de las sombras de las luces cercanas."),
        "rt_local_shadows" => ("Sombras locales con trazado",
            "Calidad de las sombras de las luces cercanas con trazado de rayos."),
        "rt_lod_light_shadows" => ("Luces lejanas con trazado",
            "Usa el trazado de rayos para las sombras de las luces lejanas."),
        "rt_dynamic_shadows" => ("Sombras móviles con trazado",
            "Usa el trazado de rayos para las sombras de los objetos en movimiento."),
        "bvh_quality" => ("Detalle del trazado de rayos",
            "Calidad de las estructuras con las que el juego traza los rayos por la escena."),
        "directional_screen_space_shadow_quality" => ("Sombras del sol en pantalla",
            "Calidad de las sombras del sol calculadas con lo que se ve en pantalla."),
        "world_height_shadow_quality" => ("Sombras del terreno",
            "Calidad de las sombras calculadas con la altura del terreno."),
        "shadow_alpha_shadow_quality" => ("Sombras de transparencias",
            "Calidad de las sombras de las superficies transparentes."),
        "shadow_alpha_tinted_shadows" => ("Sombras tintadas", "Las superficies transparentes dan color a su sombra."),
        "shadow_grass_shadows" => ("Sombras de la hierba", "Calidad de las sombras de la hierba."),
        "shadow_long_shadows" => ("Sombras largas", "Los objetos pueden proyectar sombras largas."),
        "shadow_particle_shadows" => ("Sombras de partículas", "Las partículas proyectan sombra."),
        "shadow_soft_shadows" => ("Sombras suaves", "Calidad de los bordes suaves de las sombras."),
        // Lighting and fog.
        "ambient_lighting_quality" => ("Luz ambiental", "Calidad de la luz ambiental. El juego la deja en Media."),
        "global_illumination_quality" => ("Iluminación global", "Calidad de la luz que rebota en las superficies."),
        "volumetrics_quality" => ("Niebla y rayos de luz", "Calidad de efectos como la niebla y los rayos de luz."),
        "lighting_quality" => ("Iluminación", "Calidad de la iluminación de la escena."),
        "particle_lighting_quality" => ("Luz de las partículas",
            "Calidad de la luz sobre las partículas. El juego la deja en Baja."),
        "volumetrics_lighting_quality" => ("Luz en la niebla",
            "Calidad de la luz en la niebla y en otros efectos del aire."),
        "volumetrics_raymarch_quality" => ("Cálculo de la niebla",
            "Pasos con los que se calculan la niebla y efectos parecidos. El juego los deja en Media."),
        "volumetrics_raymarch_resolution_unclamped" => ("Niebla sin límite de resolución",
            "Quita el límite de resolución al calcular la luz en la niebla y en efectos parecidos."),
        "alpha_transmission" => ("Luz por superficies finas",
            "Calidad de la luz que atraviesa hojas, telas y otras superficies finas."),
        "subsurface_scatter_quality" => ("Luz bajo la piel",
            "Calidad de la luz que se dispersa justo debajo de superficies como la piel."),
        "lens_flares_screen_res_div_exponent" => ("Resolución de los destellos",
            "Resolución de los destellos de la lente, como fracción de la pantalla."),
        "timecycle_quality" => ("Hora del día",
            "Calidad de la iluminación y de otros efectos que cambian con la hora del día."),
        // Water and reflections.
        "water_quality" => ("Agua", "Calidad del agua de la escena."),
        "reflection_quality" => ("Reflejos", "Calidad de los reflejos."),
        "mirror_quality" => ("Espejos", "Calidad de los reflejos en los espejos."),
        "water_lighting_quality" => ("Iluminación del agua", "Calidad de la iluminación del agua."),
        "water_reflection_res_x" => ("Anchura del reflejo del agua", "Anchura del reflejo en el agua, en píxeles."),
        "water_reflection_res_y" => ("Altura del reflejo del agua", "Altura del reflejo en el agua, en píxeles."),
        "water_reflection_ssr" => ("Reflejos del agua en pantalla",
            "Dibuja los reflejos del agua con lo que se ve en pantalla."),
        "water_simulation_quality" => ("Movimiento del agua", "Calidad de la simulación del agua."),
        "water_surface_wave_sim_quality" => ("Olas de la superficie", "Calidad de las olas en la superficie del agua."),
        "water_tessellation_quality" => ("Detalle del agua",
            "Lo pequeñas que son las piezas en las que el juego divide la superficie del agua."),
        "ssro_sample_count" => ("Muestras de reflejos y sombra",
            "Cuántas muestras de la pantalla toma el juego para los reflejos y para oscurecer donde no llega la luz."),
        // Textures and distance.
        "grass_lod" => ("Distancia de la hierba", "Hasta dónde conserva su detalle la hierba."),
        "lod_scale" => ("Distancia de los objetos", "Hasta dónde conservan su detalle los objetos."),
        "tex_lod_scale_global" => ("Distancia de las texturas", "Hasta dónde conservan su detalle las texturas."),
        "tex_lod_scale_mat_high" => ("Distancia de material detallado",
            "Hasta dónde conservan su detalle las texturas de los materiales de detalle alto."),
        "tex_lod_scale_mat_med" => ("Distancia de material medio",
            "Hasta dónde conservan su detalle las texturas de los materiales de detalle medio."),
        "tex_lod_scale_mat_low" => ("Distancia de material sencillo",
            "Hasta dónde conservan su detalle las texturas de los materiales de detalle bajo."),
        "tex_lod_scale_buildings" => ("Distancia de textura, edificios",
            "Hasta dónde conservan su detalle las texturas de los edificios."),
        "tex_lod_scale_objects" => ("Distancia de textura, objetos",
            "Hasta dónde conservan su detalle las texturas de los objetos."),
        "tex_lod_scale_hd" => ("Distancia de modelo detallado",
            "Hasta dónde conservan su detalle las texturas de los modelos de detalle alto."),
        "tex_lod_scale_orphan_hd" => ("Distancia de modelos sueltos",
            "Hasta dónde conservan su detalle las texturas de los modelos de detalle alto que no dependen de otro."),
        "tex_lod_scale_lod" => ("Texturas de modelos lejanos",
            "Hasta dónde conservan su detalle las texturas de los modelos lejanos."),
        "tex_lod_scale_slod1" => ("Texturas muy lejanas, nivel 1",
            "Hasta dónde conservan su detalle las texturas del primer nivel de modelos muy lejanos."),
        "tex_lod_scale_slod2" => ("Texturas muy lejanas, nivel 2",
            "Hasta dónde conservan su detalle las texturas del segundo nivel de modelos muy lejanos."),
        "tex_lod_scale_slod3" => ("Texturas muy lejanas, nivel 3",
            "Hasta dónde conservan su detalle las texturas del tercer nivel de modelos muy lejanos."),
        "tex_lod_scale_slod4" => ("Texturas muy lejanas, nivel 4",
            "Hasta dónde conservan su detalle las texturas del cuarto nivel de modelos muy lejanos."),
        "texture_streaming_quality" => ("Streaming de texturas",
            "Calidad de la carga de texturas mientras te mueves por el mundo."),
        "max_tex_upgrades_per_frame" => ("Texturas por fotograma",
            "Cuántas texturas pueden pasar a un nivel más detallado en un fotograma."),
        "manual_mip_bias" => ("Ajuste del nivel de textura",
            "Los valores negativos dan nitidez a las texturas y los positivos las suavizan."),
        "decoration_resolution_shift" => ("Resolución de decoración",
            "Resolución de las texturas de decoración, como fracción de su tamaño completo."),
        "small_cull_threshold" => ("Descarte de objetos pequeños",
            "Los objetos más pequeños que esto se ocultan: con valores bajos se ven más."),
        "imposter_quality" => ("Sustitutos lejanos",
            "Calidad de las imágenes planas que ocupan el lugar de los objetos lejanos."),
        // World, vehicles and people.
        "particle_quality" => ("Partículas", "Calidad de partículas como el humo, las chispas y el polvo."),
        "tree_quality" => ("Árboles", "Calidad de los árboles de la escena."),
        "vehicle_hd_count" => ("Vehículos en alto detalle", "Cuántos vehículos pueden verse en alto detalle a la vez."),
        "vehicle_lod_bias" => ("Ajuste de detalle de vehículos",
            "Ajusta el nivel de detalle que el juego elige para los vehículos."),
        "vehicle_max_texture_quality" => ("Textura máxima de vehículos",
            "La calidad de textura más alta que pueden usar los vehículos."),
        "damage_models_enabled" => ("Modelos de daño", "Muestra los daños en los vehículos y los objetos."),
        "ped_max_texture_quality" => ("Textura máxima de personas",
            "La calidad de textura más alta que pueden usar las personas."),
        "ped_prop_max_texture_quality" => ("Textura máxima de accesorios",
            "La calidad de textura más alta que pueden usar los accesorios de las personas."),
        "weapon_max_texture_quality" => ("Textura máxima de armas",
            "La calidad de textura más alta que pueden usar las armas."),
        "hair_gpu_memory_budget" => ("Memoria del pelo", "Cuánta memoria de la gráfica reserva el juego para el pelo."),
        "hair_simulation_quality" => ("Movimiento del pelo", "Calidad de la simulación del pelo."),
        "fur_display_quality" => ("Pelaje", "Calidad del pelaje que dibuja el juego."),
        "tessellation" => ("Detalle de las superficies",
            "Lo pequeñas que son las piezas en las que el juego divide las superficies."),
        "pom_quality" => ("Relieve de las superficies",
            "Calidad del efecto de profundidad que da relieve a las texturas planas."),
        "decal_quality" => ("Calcomanías", "Calidad de las marcas que hay sobre las superficies."),
        "deepsurface_quality" => ("Nieve, barro y arena",
            "Calidad de las superficies que se deforman, como la nieve, el barro y la arena."),
        "map_msaa" => ("Bordes suaves del mapa", "Usa varias muestras por píxel para suavizar los bordes del mapa."),
        "vrs_enabled" => ("Sombreado de tasa variable",
            "La gráfica puede calcular unas partes de la imagen con más detalle que otras."),
        "async_compute_enabled" => ("Cómputo asíncrono",
            "El juego puede mandar cálculos a una cola aparte de la gráfica."),
        "transfer_queues_enabled" => ("Colas de transferencia",
            "El juego puede usar colas aparte para mover datos."),
        _ => return None,
    })
}

/// A key binding's `(label, about)` by its `ControlMeta::key`.
pub(super) fn binding(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "MoveUp" => ("Avanzar / Acelerar", "Stick izquierdo arriba: avanza a pie y acelera si conduces con el teclado."),
        "MoveDown" => ("Retroceder / Frenar",
            "Stick izquierdo abajo: retrocede a pie, y frena o da marcha atrás si conduces con el teclado."),
        "MoveLeft" => ("Ir o girar a la izquierda", "Stick izquierdo a la izquierda."),
        "MoveRight" => ("Ir o girar a la derecha", "Stick izquierdo a la derecha."),
        "Sprint" => ("Esprint automático (opcional)",
            "Tecla aparte para esprintar mientras te mueves, según el modo de esprint. En la distribución clásica ya \
             se esprinta con A."),
        "RT" => ("Disparar / Gatillo derecho", "Gatillo derecho: dispara a pie y da gas en las aeronaves."),
        "LT" => ("Apuntar / Gatillo izquierdo", "Gatillo izquierdo: apunta a pie y quita gas en las aeronaves."),
        "A" => ("Esprintar / Confirmar (A)",
            "Botón A de Xbox: esprintar en la distribución clásica y confirmar en los menús."),
        "B" => ("Recargar / Cancelar (B)",
            "Botón B de Xbox: recargar en la distribución clásica y cancelar o volver en los menús."),
        "X" => ("Saltar / Cuerpo a cuerpo (X)",
            "Botón X de Xbox: saltar o trepar en la distribución clásica, saltar con el barco, conducción automática y \
             cambiar de arma en el coche."),
        "Y" => ("Entrar / Salir del vehículo (Y)", "Botón Y de Xbox."),
        "LB" => ("Rueda de armas / Equipo (LB)", "Botón superior izquierdo de Xbox."),
        "RB" => ("Cubrirse / Disparar en coche (RB)", "Botón superior derecho de Xbox."),
        "LS" => ("Agacharse / Claxon (LS)",
            "Clic del stick izquierdo: agacharse a pie en la distribución clásica, claxon en los vehículos y tren de \
             aterrizaje en las aeronaves."),
        "RS" => ("Mirar atrás (RS)", "Clic del stick derecho."),
        "Focus" => ("Concentración / Especial (LS+RS)", "Pulsa LS y RS a la vez con una sola tecla."),
        "Menu" => ("Pausa / Menú (Start)", "Abre el menú de pausa."),
        "View" => ("Cámara / Mapa (Vista)", "Cambia la distancia de la cámara o abre el mapa."),
        "DpadUp" => ("Cruceta arriba (teléfono)", "Cruceta arriba: el teléfono."),
        "DpadDown" => ("Cruceta abajo", "Cruceta abajo: navegación rápida."),
        "DpadLeft" => ("Cruceta izquierda", "Cruceta izquierda: menú del vehículo."),
        "DpadRight" => ("Interactuar (cruceta der.)",
            "Cruceta derecha: interactuar con lo que tienes cerca y menú del compañero."),
        "Handbrake" => ("Freno de mano (A)",
            "Freno de mano de los vehículos de tierra si conduces con el teclado (en los barcos, Espacio sigue siendo \
             saltar)."),
        "AircraftYawLeft" => ("Aeronave: girar a la izquierda (X)",
            "Guiñada a la izquierda en las aeronaves si conduces con el teclado (si es la Q, Espacio hace de RB)."),
        "AircraftYawRight" => ("Aeronave: girar a la derecha (B)",
            "Guiñada a la derecha en las aeronaves si conduces con el teclado (Supr la desactiva)."),
        "Headlights" => ("Faros del vehículo (nativo)",
            "Enciende y apaga los faros del coche sin agacharte. Necesita las acciones nativas de PC."),
        "QuickThrow" => ("Lanzamiento rápido / Detonar",
            "Lanza rápido mientras apuntas y detona los explosivos. Necesita las acciones nativas de PC."),
        "SwitchShoulder" => ("Cambiar de hombro (al apuntar)",
            "Pasa la cámara al otro hombro al apuntar a pie, sin saltar. Necesita las acciones nativas de PC."),
        "Dive" => ("Bucear (nativo)", "Te sumerge mientras nadas. Necesita las acciones nativas de PC."),
        "VehicleAim" => ("Apuntar desde el vehículo",
            "Apunta desde el coche o el barco sin frenar ni abrir la rueda de armas. Necesita las acciones nativas de PC."),
        "RightStickMouse" => ("Ratón como stick derecho",
            "Mantenla pulsada para mover con el ratón el stick derecho en círculo, sin saltos: hacer puentes, forzar \
             cerraduras y pescar."),
        "LookUp" => ("Stick derecho arriba",
            "Stick derecho arriba con el teclado, para hacer puentes y forzar cerraduras. En los vehículos, W y S siguen \
             siendo el stick izquierdo."),
        "LookDown" => ("Stick derecho abajo",
            "Stick derecho abajo con el teclado, para hacer puentes y forzar cerraduras."),
        "LookLeft" => ("Stick derecho a la izquierda",
            "Stick derecho a la izquierda con el teclado, para hacer puentes y forzar cerraduras."),
        "LookRight" => ("Stick derecho a la derecha",
            "Stick derecho a la derecha con el teclado, para hacer puentes y forzar cerraduras."),
        _ => return None,
    })
}

/// The `(label, about)` of a control that is not a key, by its English label.
pub(super) fn control(label: &str) -> Option<(&'static str, &'static str)> {
    Some(match label {
        // [ and ] are where a Spanish keyboard has these two.
        "Aim sensitivity" => ("Sensibilidad del ratón",
            "Cuánto gira la cámara con el ratón, en radianes por paso. Al jugar la cambian las teclas ' y ¡ ([ y ] en un \
             teclado inglés)."),
        "Stick sensitivity" => ("Sensibilidad como stick",
            "Velocidad del ratón cuando hace de stick derecho: en la rueda de armas y mientras mantienes su tecla."),
        "Invert Y" => ("Invertir eje Y", "Invierte arriba y abajo al apuntar con el ratón."),
        "Sprint mode" => ("Modo de esprint",
            "Qué hace la tecla de esprint automático: pulsar A sin parar, mantener A, o pulsar o mantener el stick \
             izquierdo (LS, para la distribución FPS estándar)."),
        "Keyboard driving" => ("Conducir con el teclado",
            "W y S aceleran y frenan, Mayús y Ctrl inclinan y Espacio es el freno de mano (en los barcos, saltar). Las teclas \
             que giran las aeronaves están en Teclas. F5 lo cambia."),
        "Vehicle auto-center" => ("Centrar la cámara al conducir",
            "La cámara vuelve detrás del vehículo: Automático espera 1.5 s tras mover el ratón, Desactivado no la centra \
             nunca y Activado es lo normal del juego. F8 lo cambia al jugar."),
        "Native PC actions" => ("Acciones nativas de PC",
            "Controles de PC del propio juego: armas con la rueda, faros, lanzamiento rápido, cambiar de hombro, bucear y \
             apuntar desde el coche. Sus teclas están en Teclas."),
        "Wheel weapon switch" => ("Cambiar de arma con la rueda",
            "La rueda del ratón cambia de arma a pie y de objeto en la rueda de armas. El zoom del mapa y los menús no \
             cambian."),
        "Button prompts" => ("Iconos de los botones",
            "Los iconos que enseña el juego: Automático (teclas si usas teclado y ratón), Teclado, Xbox o PlayStation."),
        "Preset: Standard" => ("Distribución estándar",
            "Pone A, B, X, LS, Vista y el esprint como en la distribución estándar. La sensibilidad y lo demás no cambian."),
        "Preset: Classic" => ("Distribución clásica",
            "Pone A, B, X, LS, Vista y el esprint como en la distribución clásica. La sensibilidad y lo demás no cambian."),
        "Reset all controls to defaults" => ("Restablecer todos los controles",
            "Devuelve la sensibilidad, las opciones y las teclas a su valor por defecto."),
        "Key binding" => ("Tecla", "Esta acción no está disponible."),
        _ => return None,
    })
}

/// A choice of the setting `key`, or a step of a control (which has no key).
/// Numbers and most names have none: they are the same in English.
pub(super) fn choice(key: &str, text: &str) -> Option<&'static str> {
    Some(match (key, text) {
        ("upscaler", "off") => "El del juego",
        // Beside the slider there is room for little more than a number.
        ("upscaler_sharpening", "off") => "No",
        ("frame_generation", "off") => "Desactivada",
        ("panel_position", "top-left") => "Arriba a la izquierda",
        ("panel_position", "top-right") => "Arriba a la derecha",
        ("panel_position", "bottom-left") => "Abajo a la izquierda",
        ("panel_position", "bottom-right") => "Abajo a la derecha",
        ("texture_detail", "full") => "Completo",
        ("texture_detail", "1 level down") => "Mitad",
        ("texture_detail", "2 levels down") => "Un cuarto",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", "0") => "Completa",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", "1") => "Mitad",
        ("decoration_resolution_shift" | "lens_flares_screen_res_div_exponent", "2") => "Un cuarto",
        (_, "mvfg") => "MVFG",
        (_, "off") => "Desactivado",
        (_, "on") => "Activado",
        (_, "auto") => "Automático",
        (_, "always") => "Siempre",
        (_, "unlimited") => "Sin límite",
        (_, "native") => "Nativo",
        (_, "ultra quality") => "Ultra calidad",
        (_, "quality") => "Calidad",
        (_, "balanced") => "Equilibrado",
        (_, "performance") => "Rendimiento",
        (_, "ultra performance") => "Ultra rendimiento",
        (_, "borderless") => "Sin bordes",
        (_, "windowed") => "Ventana",
        (_, "linear") => "Lineal",
        (_, "quadratic") => "Cuadrática",
        (_, "low") => "Baja",
        (_, "medium") => "Media",
        (_, "high") => "Alta",
        (_, "ultra") => "Ultra",
        // The controls' own.
        (_, "auto (1.5s)") => "Automático (1.5 s)",
        (_, "tap") => "Pulsar A",
        (_, "holda") => "Mantener A",
        (_, "click") => "Pulsar LS",
        (_, "hold") => "Mantener LS",
        (_, "keys") => "Teclado",
        (_, "xbox") => "Xbox",
        (_, "playstation") => "PlayStation",
        _ => return None,
    })
}

/// A key's name, by `mnk`'s. Letters, digits, `F1` and the like stay.
pub(super) fn key(name: &str) -> Option<&'static str> {
    Some(match name {
        "(unbound)" => "(sin asignar)",
        "(off)" => "(desactivado)",
        "none" => "sin asignar",
        "Mouse1" => "Ratón 1",
        "Mouse2" => "Ratón 2",
        "Mouse3" => "Ratón 3",
        "Mouse4" => "Ratón 4",
        "Mouse5" => "Ratón 5",
        "WheelUp" => "Rueda arriba",
        "WheelDown" => "Rueda abajo",
        "Backspace" => "Retroceso",
        "Enter" => "Intro",
        "Shift" => "Mayús",
        "LShift" => "Mayús izq.",
        "RShift" => "Mayús der.",
        "LCtrl" => "Ctrl izq.",
        "RCtrl" => "Ctrl der.",
        "LAlt" => "Alt izq.",
        "RAlt" => "Alt Gr",
        "CapsLock" => "Bloq Mayús",
        "Space" => "Espacio",
        "PageUp" => "Re Pág",
        "PageDown" => "Av Pág",
        "End" => "Fin",
        "Home" => "Inicio",
        "Left" => "Flecha izq.",
        "Up" => "Flecha arriba",
        "Right" => "Flecha der.",
        "Down" => "Flecha abajo",
        "Delete" => "Supr",
        // The English names are what a US keyboard has on them; these are the same keys on a Spanish one.
        "Semicolon" => "`",
        "Equals" => "+",
        "Comma" => "Coma",
        "Minus" => "-",
        "Period" => "Punto",
        "Slash" => "Ç",
        "Grave" => "Ñ",
        "LBracket" => "'",
        "Backslash" => "º",
        "RBracket" => "¡",
        "Quote" => "´",
        _ => return None,
    })
}

/// The menu's own words, by their English.
pub(super) fn ui(en: &str) -> Option<&'static str> {
    Some(match en {
        // Tabs.
        "Graphics" => "Gráficos",
        "Display" => "Pantalla",
        "Controls" => "Controles",
        "Key bindings" => "Teclas",
        "Advanced" => "Avanzado",
        // Groups.
        "Image quality" => "Calidad de imagen",
        "Smoothness and response" => "Fluidez y respuesta",
        "Detail" => "Detalle",
        "Effects" => "Efectos",
        "Experimental" => "Experimental",
        "More" => "Más",
        "Screen" => "Ventana y resolución",
        "Brightness and HDR" => "Brillo y HDR",
        "Camera" => "Cámara",
        "Overlays" => "Paneles",
        "Controller" => "Mando",
        "Mouse" => "Ratón",
        "Keyboard" => "Teclado",
        "Driving" => "Conducción",
        "On foot" => "A pie",
        "Combat" => "Combate",
        "Vehicles" => "Vehículos",
        "Aircraft" => "Aeronaves",
        "Phone and menus" => "Teléfono y menús",
        "Minigames" => "Minijuegos",
        "Layouts and defaults" => "Distribuciones y valores por defecto",
        "Rendering" => "Renderizado",
        "Engine overrides" => "Ajustes del motor",
        "Console settings that were never tested on PC. Some do nothing, and some can break the picture." => {
            "Ajustes de consola que nunca se probaron en PC. Algunos no hacen nada y otros pueden estropear la imagen."
        }
        "Shadows and ray tracing" => "Sombras y trazado de rayos",
        "Lighting and fog" => "Iluminación y niebla",
        "Water and reflections" => "Agua y reflejos",
        "Textures and distance" => "Texturas y distancia",
        "World, vehicles and people" => "Mundo, vehículos y personas",
        // Hints and facts.
        "Cancel" => "Cancelar",
        "Clear" => "Borrar",
        "Hide" => "Ocultar",
        "Move" => "Mover",
        "Change" => "Cambiar",
        "Next tab" => "Siguiente pestaña",
        "Game" => "Juego",
        "Environment" => "Entorno",
        "Next start" => "Próximo inicio",
        "Now" => "Ahora",
        "Now, the picture resets once" => "Ahora, reiniciando la imagen",
        "Now, and saved" => "Ahora, y se guarda",
        "Applies" => "Se aplica",
        "Default" => "Por defecto",
        "Press again to reset" => "Pulsa otra vez",
        "Press a key" => "Pulsa una tecla",
        "Apply" => "Aplicar",
        "Reset" => "Restablecer",
        "File:" => "Archivo:",
        "This run:" => "Esta sesión:",
        "No hooks for this build: the title's settings are not changed." => {
            "Esta versión del juego no es compatible: sus ajustes no se cambian."
        }
        "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears." => {
            "Pulsa una tecla o un botón del ratón (1 a 5). Esc cancela y Supr quita la asignación."
        }
        // Statuses.
        "Rebind cancelled." => "Reasignación cancelada.",
        "Bound to" => "Asignada a",
        "Binding cleared." => "Asignación borrada.",
        "Reset all controls to defaults." => "Controles restablecidos.",
        "Layout preset applied." => "Distribución aplicada.",
        "Mouse and keyboard are off. Turn them on in the launcher." => {
            "El teclado y el ratón están desactivados. Actívalos en el launcher."
        }
        "Could not save it." => "No se pudo guardar.",
        "Could not save the settings. Check file access and try again." => {
            "No se pudieron guardar los ajustes. Comprueba el acceso al archivo e inténtalo de nuevo."
        }
        ", from the next start" => ", desde el próximo inicio",
        // The panel's own words (`suspect_overlay`).
        "Close" => "Cerrar",
        "VRAM in use" => "VRAM en uso",
        "Reset to default" => "Restablecer",
        _ => return None,
    })
}

/// What an option says of itself (`suspect_gpu`'s and this crate's
/// statuses), sentence by sentence. `{}` is a value, or a reason with words
/// here of its own; a sentence or a reason not listed stays as it is given.
const STATUSES: &[(&str, &str)] = &[
    // This crate's.
    ("No effect while HDR10 is inactive.", "Sin efecto mientras HDR10 no esté activo."),
    ("HDR10 display peak used by the game is {} nits.", "El juego usa {} nits como brillo máximo de la pantalla HDR10."),
    ("Rain Fix unavailable.", "El arreglo de la lluvia no está disponible."),
    ("Requires the weather hook for build 1.0.2.1.", "Necesita la versión 1.0.2.1 del juego."),
    ("Stick response inactive on this build.", "La respuesta de los sticks no funciona en esta versión del juego."),
    ("Your choices are saved.", "Lo que elijas se guarda."),
    ("Crowd density hooks are unavailable for this build.", "No disponible en esta versión del juego."),
    ("Traffic density hooks are unavailable for this build.", "No disponible en esta versión del juego."),
    // Upscaling and sharpening.
    ("Not there: {}.", "No disponible: {}."),
    ("{} not there: {}.", "{} no está disponible: {}."),
    ("Waits for the title's frame reset.", "Espera a que el juego reinicie la imagen."),
    ("Taken at the next start.", "Se aplica en el próximo inicio."),
    ("{} answers.", "{} está escalando."),
    ("Asked: {}; running: FSR {}.", "Elegida: {}; en uso: FSR {}."),
    ("Asked: {}; taken when FSR next upscales.", "Elegida: {}; se aplica cuando FSR vuelva a escalar."),
    ("Off (filter: {}).", "Desactivada (filtro: {})."),
    ("FSR's own sharpening (RCAS).", "La nitidez propia de FSR (RCAS)."),
    ("The title's own upscaler is not sharpened.", "El escalador del juego no lleva nitidez."),
    ("{} failed: {}.", "{} ha fallado: {}."),
    ("{} on {}'s picture (linear HDR).", "{} sobre la imagen de {} (HDR lineal)."),
    ("{} on {}'s picture (SDR).", "{} sobre la imagen de {} (SDR)."),
    ("{} on {}'s picture.", "{} sobre la imagen de {}."),
    // Frame generation and latency.
    ("Intel XeSS {} generates {}x.", "Intel XeSS {} genera {}x."),
    ("Intel XeSS {} generates {}x ({}x asked; this libxess_fg.dll goes to {}x: more needs 1.3.1.78).",
        "Intel XeSS {} genera {}x (pedido {}x; tu libxess_fg.dll llega a {}x: para más, la 1.3.1.78)."),
    ("Intel XeSS frame generation waits for the upscaler's frames.",
        "La generación de Intel XeSS espera los fotogramas del escalado."),
    ("Intel XeSS frame generation waits for the upscaler's frames ({}x asked; this libxess_fg.dll goes to {}x: more needs \
      1.3.1.78).",
        "La generación de Intel XeSS espera los fotogramas del escalado (pedido {}x; tu libxess_fg.dll llega a {}x: para más, \
         la 1.3.1.78)."),
    ("Intel XeSS frame generation starts with the game, and needs libxess_fg.dll and libxell.dll in the xess folder.",
        "La generación de Intel XeSS empieza al iniciar el juego, y necesita libxess_fg.dll y libxell.dll en la carpeta \
         xess."),
    ("Needs FSR or XeSS upscaling.", "Necesita el escalado con FSR o XeSS."),
    ("{}: taken at the title's next present.", "{}: empieza con la próxima imagen."),
    ("FSR generates {} to each frame ({}x), by {}.", "FSR añade {} por fotograma ({}x), con la versión {}."),
    ("MVFG, the layer's own, generates {} to each frame ({}x).", "MVFG, el propio del motor, añade {} por fotograma ({}x)."),
    ("Its most is {}x.", "Como máximo da {}x."),
    ("AMD Radeon cards only.", "Solo para tarjetas AMD Radeon."),
    ("Paused while XeSS frame generation uses Intel XeLL.",
        "En pausa mientras la generación de fotogramas de XeSS usa Intel XeLL."),
    ("Paused while frame generation runs.", "En pausa mientras funciona la generación de fotogramas."),
    ("Given to the driver at the title's next frame.", "Se entrega al controlador en el próximo fotograma."),
    ("The driver refused it.", "El controlador lo ha rechazado."),
    // The picture and the panels.
    ("not in effect: the title's band choice is not the layer's on this build", "Sin efecto en esta versión del juego."),
    ("Active: HDR10 (paper white {} nits).", "Activo: HDR10 (HUD a {} nits)."),
    ("Requested, but Windows HDR is off on this display (running SDR).",
        "Pedido, pero el HDR de Windows está desactivado en esta pantalla: se usa SDR."),
    ("now: borderless fullscreen", "Ahora: pantalla completa sin bordes"),
    ("now: windowed", "Ahora: en ventana"),
    ("Performance alerts dismissed until you restart the game.",
        "Avisos de rendimiento ocultos hasta que reinicies el juego."),
    ("Limiter bar hidden.", "Barra oculta."),
    ("Press {} to show it again.", "Pulsa {} para volver a verla."),
    // The reasons and values in them.
    ("{} (the card's default)", "{} (lo normal en tu tarjeta)"),
    ("the newest", "la más reciente"),
    ("{} (offered)", "{} (disponible)"),
    ("given up for the rest of the run: {}", "descartado en esta sesión: {}"),
    ("no hooks for this build (the upscaler's pick)", "esta versión del juego no es compatible"),
    ("a hook of the title's upscaler was not placed", "no se pudo enganchar el escalador del juego"),
    ("no import {}", "al juego le falta {}"),
    ("neither FSR nor XeSS is there", "no están ni FSR ni XeSS"),
    ("not readied", "no se ha preparado"),
    ("no {} in xess\\ beside victory-suspect.exe or beside victory-suspect.exe, and SUSPECT_XESS_PATH unset",
        "falta {} en la carpeta xess, junto a victory-suspect.exe"),
    ("the FidelityFX runtime offers no upscaler on this device ({})", "FidelityFX no ofrece escalado en esta tarjeta ({})"),
    ("AMD's FidelityFX runtime offers no frame generation on this card",
        "FidelityFX no ofrece generación de fotogramas en esta tarjeta"),
    ("no amd_fidelityfx_loader_dx12.dll in the fsr folder beside the program, and SUSPECT_FSR_PATH names no other",
        "falta amd_fidelityfx_loader_dx12.dll en la carpeta fsr, junto a victory-suspect.exe"),
    ("no FidelityFX loader at {}", "FidelityFX no está en {}"),
    ("amdxc64.dll is not loaded (not AMD's driver)", "amdxc64.dll no está cargado (no es el controlador de AMD)"),
    ("the driver has no AmdExtD3DCreateInterface (update the AMD driver)", "actualiza el controlador de AMD"),
    ("the driver has no Anti-Lag 2 ({}; Adrenalin 24.x or newer has it)",
        "el controlador no tiene Anti-Lag 2 ({}; viene en Adrenalin 24 y posteriores)"),
    ("the driver refused Anti-Lag 2 ({})", "el controlador ha rechazado Anti-Lag 2 ({})"),
];

/// How an option stands, in Spanish as far as [`STATUSES`] goes.
pub(super) fn status(text: &str) -> String {
    text.split_inclusive(". ").map(|sentence| match sentence.strip_suffix(' ') {
        Some(sentence) => phrase(sentence) + " ",
        None => phrase(sentence),
    }).collect()
}

fn phrase(text: &str) -> String {
    let found = STATUSES.iter().find_map(|(en, es)| Some((values(en, text)?, es)));
    let Some((values, es)) = found else { return text.to_owned() };
    let mut parts = es.split("{}");
    let mut said = parts.next().unwrap_or_default().to_owned();
    for (value, part) in values.into_iter().zip(parts) {
        said += &phrase(value);
        said += part;
    }
    said
}

/// What stands at each `{}` of `pattern` in `text`; none if it is not one.
fn values<'a>(pattern: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts = pattern.split("{}").peekable();
    let mut rest = text.strip_prefix(parts.next()?)?;
    let mut found = Vec::new();
    while let Some(part) = parts.next() {
        let (value, after) = if parts.peek().is_some() { rest.split_once(part)? } else { (rest.strip_suffix(part)?, "") };
        if value.is_empty() {
            return None;
        }
        found.push(value);
        rest = after;
    }
    rest.is_empty().then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_are_told_sentence_by_sentence() {
        for (en, es) in [
            ("", ""),
            ("AMD Radeon cards only.", "Solo para tarjetas AMD Radeon."),
            ("FSR 4.1.0 answers.", "FSR 4.1.0 está escalando."),
            ("now: windowed", "Ahora: en ventana"),
            ("Asked: FSR 4 (the card's default); running: FSR 4.0.2.",
                "Elegida: FSR 4 (lo normal en tu tarjeta); en uso: FSR 4.0.2."),
            ("XeSS not there: no libxess.dll in xess\\ beside victory-suspect.exe or beside victory-suspect.exe, and \
              SUSPECT_XESS_PATH unset. FSR 3.1.4 answers.",
                "XeSS no está disponible: falta libxess.dll en la carpeta xess, junto a victory-suspect.exe. \
                 FSR 3.1.4 está escalando."),
            ("FSR generates 1 to each frame (2x), by 3.1.4 (offered). Its most is 2x.",
                "FSR añade 1 por fotograma (2x), con la versión 3.1.4 (disponible). Como máximo da 2x."),
            ("AMD RCAS on XeSS's picture (linear HDR).", "AMD RCAS sobre la imagen de XeSS (HDR lineal)."),
            ("AMD RCAS on XeSS's picture.", "AMD RCAS sobre la imagen de XeSS."),
            ("Rain Fix unavailable. Requires the weather hook for build 1.0.2.1.",
                "El arreglo de la lluvia no está disponible. Necesita la versión 1.0.2.1 del juego."),
            // A reason or a sentence without words here stays as it was given.
            ("Not there: 0x80004005 (E_FAIL).", "No disponible: 0x80004005 (E_FAIL)."),
            ("Something else. The driver refused it.", "Something else. El controlador lo ha rechazado."),
        ] {
            assert_eq!(status(en), es);
        }
    }

    #[test]
    fn every_status_has_its_values_in_spanish_too() {
        for (en, es) in STATUSES {
            assert_eq!(en.matches("{}").count(), es.matches("{}").count(), "{en}");
            assert!(!en.contains(". "), "one sentence at a time: {en}");
            // The first that fits is the one meant.
            let text = en.replace("{}", "7");
            let first = STATUSES.iter().position(|(other, _)| values(other, &text).is_some());
            assert_eq!(first, STATUSES.iter().position(|(other, _)| other == en), "{en}");
        }
    }
}
