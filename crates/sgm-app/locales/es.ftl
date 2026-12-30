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
action-place-start = Colocar el inicio aquí
action-turn-start = Girar el inicio
action-play = Jugar
hint-push = Aleja las caras seleccionadas y agranda la sala
hint-pull = Acerca las caras seleccionadas y rellena la sala
hint-portal-surface = Cubre las caras seleccionadas con hormigón
hint-no-portal-surface = Cubre las caras seleccionadas con metal
hint-place-start = Selecciona primero una cara del suelo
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
panel-problems = Problemas
problems-none = El nivel está listo para jugar.
panel-controls = Controles
control-select = Clic o arrastrar: seleccionar caras
control-add = Ctrl + clic: añadir o quitar una cara
control-wall = Doble clic: seleccionar toda la pared
control-move = Arrastrar la selección o su flecha: empujar o tirar
control-orbit = Botón derecho: girar la cámara
control-pan = Botón central o Mayús + botón derecho: mover la cámara
control-zoom = Rueda: acercar o alejar
disclaimer = Proyecto de fans, sin relación con Valve.

## Problemas del nivel

problem-empty = El nivel no tiene ningún espacio abierto.
problem-out-of-bounds = Hay un bloque demasiado lejos del centro.
problem-missing-start = Falta el inicio. Selecciona una cara del suelo y colócalo.
problem-start-in-solid = El inicio está dentro de un bloque sólido.
problem-start-without-floor = El inicio no tiene suelo debajo.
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
