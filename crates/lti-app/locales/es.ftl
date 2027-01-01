# Textos de la interfaz en español.

app-title = Legacy Testing Initiative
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
action-export = Finalizar y exportar…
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
light-mode = Modo claro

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
lift-step-down = Empieza arriba. Sin botones ni receptores, baja cuando alguien se pone encima y sube 3 segundos después de que salga.
grid-on = Sin botones ni receptores, está siempre activa.
grid-all = Está activa mientras todos sus botones y receptores están activos.
starts-active = Empieza activo, y se desactiva mientras todos sus botones y receptores están activos.
panel-out = Sin botones ni receptores, está siempre extendido.
panel-all = Se extiende mientras todos sus botones y receptores están activos.
angled-panel-up = Sin botones ni receptores, está siempre inclinado.
angled-panel-all = Se inclina mientras todos sus botones y receptores están activos.
flip-panel-all = Se da la vuelta y muestra la otra superficie mientras todos sus botones y receptores están activos. Empieza con la superficie de su cara: usa P o «Admite portales».
panel-tilt = Inclinación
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
piston-pillar = Pilar
piston-panel = Panel
cube-type = Tipo de cubo
cube-storage = Cubo de almacenamiento
cube-companion = Cubo de compañía
cube-sphere = Esfera
hazard-type = Tipo de peligro
hazard-laser = Campo láser
hazard-force = Campo de fuerza
dropper-enabled = Dispensador activado
dropper-drops = Soltar el primer cubo cuando entra el jugador
dropper-respawns = Reponer el cubo automáticamente
dropper-all = Con botones o receptores, destruye su cubo y suelta otro cada vez que todos se activan.
light-white = Luz blanca
light-orange = Luz naranja
wall-concrete = Hormigón
wall-metal = Metal
wall-height = Altura
lift-height = Altura a la que sube
window-size = Tamaño de la ventana
window-small = Menos de un bloque
window-one = Un bloque
window-two = Dos bloques
sign-number = Número de la cámara
lift-blocks = { $blocks ->
    [one] { $blocks } bloque
   *[other] { $blocks } bloques
}
menu-item = ELEMENTO
menu-surface = SUPERFICIE
menu-idle = Falta una conexión: nada lo activa.
menu-portals = Admite portales
menu-trace = Conexiones visibles
trace-lights = Línea de luces
trace-sign = Solo placas
trace-hidden = Ninguna
start-open = Empezar abierto
start-out = Empezar extendido
start-on = Empezar activado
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
element-cube = Cubo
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
element-angled-panel = Panel inclinado
element-goo = Líquido tóxico
element-incinerator = Incinerador
element-turret = Torreta
element-rocket-turret = Torreta lanzacohetes
element-security-camera = Cámara de seguridad
element-glass = Cristal
element-grate = Rejilla metálica
element-ramp = Rampa
element-countdown = Cuenta atrás
element-observation-room = Sala de observación
element-light-hole = Hueco de luz
element-holed-wall = Pared con hueco
element-flip-panel = Panel giratorio
element-diagonal-wall = Pared diagonal
fit-entrance = El ascensor de entrada necesita una pared con suelo delante y bloques sólidos detrás: 3 de ancho, 5 de fondo y 2 de alto, más el suelo.
fit-exit = La salida necesita una pared con suelo delante y bloques sólidos detrás: 3 de ancho, 4 de fondo y 3 de alto, más el suelo.
fit-door = La puerta necesita un pasillo de un bloque de ancho y uno de alto.
fit-cube-dropper = El dispensador de cubos necesita un techo con dos bloques sólidos encima.
fit-emancipation-grid = La rejilla de emancipación va en el suelo o en una pared. Necesita paredes a ambos lados de cada fila, a 8 bloques de distancia como máximo, y nada más en su camino. Ctrl + R la gira.
fit-ball-launcher = El lanzador necesita una cara libre de una pared, un suelo o un techo.
fit-ball-catcher = El receptor necesita una cara libre con un bloque sólido detrás.
fit-stairs = La escalera necesita dos bloques de suelo libres seguidos, terreno sólido debajo y un bloque libre encima.
fit-portal = El portal necesita una cara libre que acepte portales.
fit-platform = La plataforma necesita una pared libre con otra enfrente, al menos dos bloques entre ellas y un bloque libre encima de todo el camino.
fit-lift = La plataforma elevadora necesita un suelo libre, bloques libres encima hasta donde sube y uno más, y terreno sólido debajo con un bloque más de profundidad de lo que sube.
fit-panel = Un pilar o un panel necesita una cara libre, con bloques libres delante hasta donde avanza y bloques sólidos detrás, uno más que esa distancia.
fit-angled-panel = Un panel inclinado necesita una cara libre del suelo o de una pared con un bloque sólido detrás. El botón derecho del ratón sobre él lo convierte en una rampa. Ctrl + R cambia el borde que se levanta.
fit-goo = El líquido tóxico necesita una cara libre del suelo o de una pared. Llena todo lo que hay alrededor a esa altura y por debajo.
fit-incinerator = El incinerador necesita cuatro bloques de suelo libres en cuadrado, con dos bloques sólidos debajo de cada uno.
fit-floor = Este elemento necesita una cara de suelo libre.
fit-wall = Este elemento necesita una cara de pared libre.
fit-pane = El cristal y las rejillas necesitan una cara libre. Se apoyan en uno de sus bordes y necesitan bloques libres delante hasta donde llegan. Ctrl + R cambia el borde.
fit-observation-room = Una sala de observación necesita una cara de pared libre con dos bloques sólidos detrás y otros tantos encima de esos. La ventana más grande ocupa dos caras contiguas. El botón derecho sobre ella elige el tamaño.
fit-light-hole = Un hueco de luz necesita una cara libre de pared o de techo, de hormigón o de metal, con un bloque sólido detrás. Queda en el centro de la cara. El botón derecho sobre él elige el color.
fit-holed-wall = Una pared con hueco necesita una cara libre. Se apoya en ella y necesita bloques libres delante hasta donde llega. El rombo gris elige su lugar en el bloque, Ctrl + R la gira y el botón derecho sobre ella elige hormigón o metal.
fit-flip-panel = Un panel giratorio necesita una cara libre con un bloque sólido detrás. Empieza con la superficie de la cara y muestra la otra cuando se activa.
fit-diagonal-wall = Una pared diagonal necesita una cara libre del suelo y bloques libres encima hasta su altura. Ctrl + R cambia su esquina, y el botón derecho sobre ella elige hormigón o metal.
starting-gun = Portal gun al inicio
gun-none = Ninguna
gun-blue = Solo el portal azul
gun-full = Los dos portales
level-music = Música
music-none = Sin música
panel-problems = Problemas
problems-none = El nivel está listo para jugar.
panel-controls = Controles
control-select = Clic o arrastrar: seleccionar caras
control-add = Ctrl + clic: añadir o quitar una cara
control-wall = Doble clic: seleccionar toda la pared
control-volume = Arrastrar de una pared a otra: seleccionar un volumen. Sus dos esquinas redondas lo ajustan
control-move = Arrastrar el borde de la selección, o Espacio + arrastrar: empujar o tirar
control-amount = + y -: añadir o quitar bloques
control-paint = P: aceptar o rechazar portales. O: invertir cada cara
control-carry = Arrastrar un elemento: moverlo. Ctrl: duplicarlo. Alt: ponerlo en las paredes ocultas
control-turn = Clic en una torreta y arrastrar el control que aparece delante: girarla. Mayús: de 45° en 45°
control-arrows = Clic en otro elemento y arrastrar su rueda: elegir hacia dónde mira
control-ends = Arrastrar los extremos del elemento seleccionado: cambiar hasta dónde va una plataforma elevadora o un pilar (la bola es donde empieza), el tamaño de un cristal, de una rejilla metálica, de una pared con hueco o de una pared diagonal, o la altura de una rejilla de emancipación
control-spot = Arrastrar el rombo gris del elemento seleccionado: elegir su lugar dentro del bloque
control-connect = K y clic: conectar o desconectar un botón y una puerta
control-keys = Supr: eliminar el elemento. Ctrl + R: girarlo
control-copy = Ctrl + C, Ctrl + V: copiar y pegar en la cara seleccionada
control-style = Clic derecho: opciones del elemento y de la superficie
control-orbit = Arrastrar el fondo, botón derecho, o Q, E, R y F: girar la cámara
control-pan = Botón central, Mayús + botón derecho, o W, A, S y D: mover la cámara
control-zoom = Rueda: acercar o alejar. Inicio: restablecer la cámara
disclaimer = Proyecto de fans, sin relación con Valve.

## Problemas del nivel

problem-empty = El nivel no tiene ningún espacio abierto.
problem-out-of-bounds = Hay un bloque demasiado lejos del centro.
problem-missing-start = Falta el inicio. Arrastra un inicio o un ascensor de entrada a la sala.
problem-missing-exit = No hay salida. Puedes probar el nivel, pero no terminará.
problem-dark = No hay sala de observación ni hueco de luz, así que el nivel está a oscuras. Son los que lo iluminan.
problem-unconnected = Hay un botón que no está conectado a nada.
problem-unconnected-catcher = Hay un receptor de esferas que no está conectado a nada.
problem-submerged = Hay un elemento debajo del líquido tóxico. Ahí solo pueden estar los cristales, las rejillas, las paredes con hueco y las rejillas de emancipación.
problem-idle = Hay un elemento que empieza desactivado y que nada activa. Conéctelo a un botón o haga que empiece activado.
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
build-cubemaps = Creando los reflejos: Portal se abre en una ventana pequeña y se cierra solo…
flashes-title = Aviso de epilepsia
flashes-text = Al crear los reflejos, Portal muestra imágenes que parpadean rápido en una ventana pequeña. No la mire si es sensible a las luces intermitentes.
build-cancelling = Cancelando…
build-cancelled = La compilación se canceló.
build-done = ¡Listo! Portal se está abriendo.
build-hint = Si el juego ya estaba abierto, escribe esto en su consola:
export-title = Exportar
export-done = ¡Listo! El mapa está en «Mapas de bonificación» en tu Portal y en este archivo:
export-hint = Envíalo a otras personas. En Portal, eligen «Mapas de bonificación», luego «Importar mapas de bonificación…» y abren el archivo.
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
error-export = No se pudo escribir el archivo: { $reason }
error-launch = El mapa está listo, pero no se pudo abrir Steam: { $reason }
error-wrong-format = Este archivo no es un nivel de Legacy Testing Initiative.
error-newer-version = Este nivel se hizo con una versión más reciente del programa.
error-malformed = El archivo está dañado.
diagnostic-leak = La sala no está cerrada, así que el juego no puede usar el mapa.
diagnostic-material = Falta una textura en el juego: { $name }
diagnostic-brush = La pieza sólida número { $id } tiene una forma no válida.
diagnostic-limit = El nivel es más grande de lo que admite el juego.
diagnostic-reflections = Portal no pudo crear los reflejos. El nivel funciona, pero el metal brillante se ve negro.
