# Textos de la interfaz en español.

app-title = Super GLaDOS Maker
untitled = Sin título

## Menús y herramientas

menu-file = Archivo
menu-edit = Editar
menu-view = Ver
menu-settings = Ajustes
action-new = Nuevo
action-open = Abrir…
action-save = Guardar
action-save-as = Guardar como…
action-quit = Salir
action-undo = Deshacer
action-redo = Rehacer
action-clear-selection = Quitar la selección
action-frame = Mostrar todo el nivel
action-portal-folder = Carpeta de Portal…
action-push = Empujar
action-pull = Tirar
action-portal-surface = Acepta portales
action-no-portal-surface = Rechaza portales
action-turn = Girar
action-connect = Conectar…
action-delete = Eliminar elemento
action-copy = Copiar
action-paste = Pegar
action-play = Jugar
hint-push = Aleja las caras seleccionadas y agranda la sala
hint-pull = Acerca las caras seleccionadas y rellena la sala
hint-portal-surface = Cubre las caras seleccionadas con hormigón
hint-no-portal-surface = Cubre las caras seleccionadas con metal
hint-connect = Después haz clic en un botón o en una puerta
hint-play = Compila el nivel y lo abre en Portal
quality-fast = Rápida (prueba)
quality-final = Final (calidad)
quality = Calidad de la compilación
language = Idioma

## Panel lateral

panel-level = Nivel
level-name = Nombre
level-size = { $cells ->
    [one] { $cells } bloque abierto
   *[other] { $cells } bloques abiertos
}
panel-selection = Selección
selection-none = Ninguna cara seleccionada
selection-count = { $faces ->
    [one] { $faces } cara seleccionada
   *[other] { $faces } caras seleccionadas
}
connection-count = { $count ->
    [one] { $count } conexión
   *[other] { $count } conexiones
}
door-open = Sin botones ni receptores, está abierta desde el principio.
door-all = Se abre mientras todos sus botones y receptores están activos.
stairs-up = Sin botones ni receptores, siempre está subida.
stairs-all = Sube mientras todos sus botones y receptores están activos.
portal-open = Sin botones ni receptores, está abierto desde el principio.
portal-all = Se abre mientras todos sus botones y receptores están activos, y cierra los demás portales fijos de su color.
platform-always = Sin botones ni receptores, va y vuelve sin parar.
platform-all = Se mueve mientras todos sus botones y receptores están activos, y se detiene donde esté cuando alguno deja de estarlo.
lift-step = Sin botones ni receptores, sube cuando alguien se pone encima y baja 3 segundos después de que salga.
lift-all = Sube mientras todos sus botones y receptores están activos.
panel-out = Sin botones ni receptores, está siempre extendido.
panel-all = Se extiende mientras todos sus botones y receptores están activos.
incinerator-open = Sin botones ni receptores, la compuerta está siempre abierta.
incinerator-all = La compuerta se abre mientras todos sus botones y receptores están activos.
incinerator-burns = El primer cubo que quema activa para siempre todo lo que esté conectado a él.
countdown-time = Tiempo que cuenta
countdown-always = Sin botones, empieza con el nivel.
countdown-all = Empieza una sola vez, cuando todos sus botones están activos, y no se detiene.
countdown-ends = Al llegar a cero, activa para siempre todo lo que esté conectado a ella.
rocket-turret-on = Sin botones ni receptores, está siempre encendida.
rocket-turret-all = Está encendida mientras todos sus botones y receptores están activos.
panel-reach = Distancia que avanza
lift-glass = Cristal
lift-concrete = Hormigón que acepta portales
lift-height = Altura a la que sube
pane-length = Hasta dónde llega
sign-number = Número
picture-shows = Qué muestra
picture-arrow = Flecha
picture-box-dispenser = Caída de un cubo
picture-box-hurt = Cuidado con los cubos que caen
picture-cake = Tarta
picture-catcher = Receptor de esferas
picture-energy-ball = Cuidado con las esferas de energía
picture-companion-cube = Cubo de compañía
picture-broken-heart = Adiós, cubo de compañía
picture-incinerator = Incinerador
picture-toxic = Líquido tóxico
picture-turret = Torreta
picture-fling-1 = Impulso: salto
picture-fling-2 = Impulso: vuelo
picture-midair-1 = Portal en el aire: disparo
picture-midair-2 = Portal en el aire: caída
picture-fountain = No beber
picture-dots-1 = 1 punto
picture-dots-2 = 2 puntos
picture-dots-3 = 3 puntos
picture-dots-4 = 4 puntos
lift-blocks = { $blocks ->
    [one] { $blocks } bloque
   *[other] { $blocks } bloques
}
connect-hint = Haz clic en uno de los elementos verdes para conectarlo o desconectarlo. Esc cancela.
button-time = Tiempo que queda pulsado
button-forever = Para siempre
button-seconds = { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
}
panel-elements = Elementos
elements-hint = Arrastra un elemento a la sala, o selecciona una o más caras y haz clic en el elemento.
element-start = Inicio
element-entrance = Ascensor de entrada
element-exit = Salida
element-door = Puerta
element-floor-button = Botón de suelo
element-pedestal-button = Botón de pedestal
element-cube = Cubo de almacenamiento
element-companion-cube = Cubo de compañía
element-cube-dropper = Dispensador de cubos
element-blue-gun-pedestal = Pedestal: portal azul
element-full-gun-pedestal = Pedestal: dos portales
element-emancipation-grid = Rejilla de emancipación
element-ball-launcher = Lanzador de esferas de energía
element-ball-catcher = Receptor de esferas de energía
element-stairs = Escalera móvil
element-blue-portal = Portal fijo: azul
element-orange-portal = Portal fijo: naranja
element-platform = Plataforma móvil
element-lift = Plataforma elevadora
element-panel = Panel o pilar móvil
element-goo = Líquido tóxico
element-incinerator = Incinerador
element-turret = Torreta
element-rocket-turret = Torreta lanzacohetes
element-security-camera = Cámara de seguridad
element-glass = Cristal
element-grate = Rejilla metálica
element-catwalk = Pasarela
element-ramp = Rampa
element-chamber-sign = Número de la cámara
element-exit-sign = Señal de salida
element-picture = Imagen o aviso
element-countdown = Cuenta atrás
fit-entrance = El ascensor de entrada necesita una pared con suelo delante y bloques sólidos detrás: 3 de ancho, 3 de fondo y 2 de alto, más el suelo.
fit-exit = La salida necesita una pared con suelo delante y bloques sólidos detrás: 3 de ancho, 4 de fondo y 3 de alto, más el suelo.
fit-door = La puerta necesita un pasillo de un bloque de ancho y uno de alto.
fit-cube-dropper = El dispensador de cubos necesita un techo con dos bloques sólidos encima.
fit-emancipation-grid = La rejilla de emancipación necesita paredes a ambos lados, a 8 bloques de distancia como máximo, y nada más en su camino. R la gira.
fit-ball-launcher = El lanzador necesita una cara libre de una pared, un suelo o un techo.
fit-ball-catcher = El receptor necesita una cara libre con un bloque sólido detrás.
fit-stairs = La escalera necesita dos bloques de suelo libres seguidos, terreno sólido debajo y un bloque libre encima.
fit-portal = El portal necesita una cara libre que acepte portales.
fit-platform = La plataforma necesita una pared libre con otra enfrente, al menos dos bloques entre ellas y un bloque libre encima de todo el camino.
fit-lift = La plataforma elevadora necesita un suelo libre, bloques libres encima hasta donde sube y uno más, y terreno sólido debajo con un bloque más de profundidad de lo que sube.
fit-panel = Un panel necesita una pared y un pilar necesita un suelo, con bloques libres delante hasta donde avanza y bloques sólidos detrás, uno más que esa distancia.
fit-goo = El líquido tóxico necesita una cara de suelo libre con terreno sólido debajo.
fit-incinerator = El incinerador necesita cuatro bloques de suelo libres en cuadrado, con dos bloques sólidos debajo de cada uno.
fit-floor = Este elemento necesita una cara de suelo libre.
fit-wall = Este elemento necesita una cara de pared libre.
fit-pane = El cristal y las rejillas necesitan una cara libre. Se apoyan en uno de sus bordes y necesitan bloques libres delante hasta donde llegan. R cambia el borde.
fit-catwalk = Una pasarela sale de una pared y necesita dos bloques libres de altura en toda su longitud.
fit-chamber-sign = Un número de cámara necesita dos bloques de pared libres, uno encima del otro.
fit-face = Puede ir en cualquier cara libre.
starting-gun = Portal gun al inicio
gun-none = Ninguna
gun-blue = Solo el portal azul
gun-full = Los dos portales
panel-problems = Problemas
problems-none = El nivel está listo para jugar.
panel-controls = Controles
control-select = Clic o arrastrar: seleccionar caras
control-add = Ctrl + clic: añadir o quitar una cara
control-wall = Doble clic: seleccionar toda la pared
control-move = Arrastrar la selección o su flecha: empujar o tirar
control-carry = Arrastrar un elemento: moverlo
control-turn = Doble clic en una torreta y arrastrar su anillo: girarla. Mayús: de 45° en 45°
control-connect = C y clic: conectar o desconectar un botón y una puerta
control-keys = Supr: eliminar el elemento. R: girarlo
control-copy = Ctrl + C, Ctrl + V: copiar y pegar en la cara seleccionada
control-style = Clic derecho en una plataforma elevadora: elegir cristal u hormigón
control-orbit = Botón derecho: girar la cámara
control-pan = Botón central o Mayús + botón derecho: mover la cámara
control-zoom = Rueda: acercar o alejar
disclaimer = Proyecto de fans, sin relación con Valve.

## Problemas del nivel

problem-empty = El nivel no tiene ningún espacio abierto.
problem-out-of-bounds = Hay un bloque demasiado lejos del centro.
problem-missing-start = Falta el inicio. Arrastra un inicio o un ascensor de entrada a la sala.
problem-missing-exit = No hay salida. Puedes probar el nivel, pero no terminará.
problem-unconnected = Hay un botón que no está conectado a nada.
problem-unconnected-catcher = Hay un receptor de esferas que no está conectado a nada.
problem-too-few-launchers = Hay más receptores de esferas que lanzadores, y cada lanzador solo llena uno.
problem-too-many-open-portals = Hay varios portales fijos del mismo color abiertos desde el principio, pero el juego solo usa uno. Conecta los demás a botones.
problem-unpaired-portal = Un portal fijo no lleva a ninguna parte: nada abre el otro color.
problem-too-many-lights = Las conexiones necesitan más luces de las que admite el juego. Acorta o quita algunas.
problem-unreachable = Hay un espacio separado del inicio.

## Preguntas

confirm-title = ¿Guardar los cambios?
confirm-text = Los cambios en “{ $name }” se perderán si no los guardas.
confirm-save = Guardar
confirm-discard = No guardar
cancel = Cancelar
close = Cerrar
recover-title = ¿Recuperar el nivel?
recover-text = El programa se cerró sin guardar “{ $name }”. Se encontró una copia automática.
recover-accept = Recuperar
recover-discard = Eliminar la copia

## Compilación

build-title = Jugar
build-preparing = Preparando…
build-vbsp = Construyendo la geometría…
build-vvis = Calculando la visibilidad…
build-vrad = Calculando la iluminación…
build-cancelling = Cancelando…
build-cancelled = La compilación se canceló.
build-done = ¡Listo! Portal se está abriendo.
build-hint = Si el juego ya estaba abierto, escribe esto en su consola:
build-failed = No se pudo compilar el nivel.
build-details = Detalles técnicos

## Errores

error-open = No se pudo abrir el nivel: { $reason }
error-save = No se pudo guardar el nivel: { $reason }
error-settings = No se pudieron guardar los ajustes: { $reason }
error-autosave = La copia automática falló: { $reason }
error-textures = No se pudieron leer las texturas del juego, así que se usan colores simples. { $reason }
error-steam-not-found = No se encontró Steam. Elige la carpeta de Portal en los ajustes.
error-portal-not-found = Portal no está instalado en Steam. Si está en otro lugar, elige la carpeta en los ajustes.
error-not-portal = Esta no es la carpeta de Portal: { $path }
error-tools-missing = A Portal le faltan las herramientas de compilación. En Linux, configura Portal en Steam para usar Proton.
error-no-runner = No se encontró Proton ni Wine. Abre Portal una vez con Proton o instala Wine.
error-system = El sistema informó de un error: { $reason }
error-tool-silent = { $tool } no respondió, así que el resultado no es fiable.
error-tool-failed = { $tool } se detuvo con un error.
error-install-map = No se pudo copiar el mapa a Portal: { $reason }
error-launch = El mapa está listo, pero no se pudo abrir Steam: { $reason }
error-wrong-format = Este archivo no es un nivel de Super GLaDOS Maker.
error-newer-version = Este nivel se hizo con una versión más reciente del programa.
error-malformed = El archivo está dañado.
diagnostic-leak = La sala no está cerrada, así que el juego no puede usar el mapa.
diagnostic-material = Falta una textura en el juego: { $name }
diagnostic-brush = La pieza sólida número { $id } tiene una forma no válida.
diagnostic-limit = El nivel es más grande de lo que admite el juego.
