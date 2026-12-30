# English texts of the interface.
# Every file in this folder must have the same messages and the same variables.

app-title = Super GLaDOS Maker
untitled = Untitled

## Menus and tools

menu-file = File
menu-edit = Edit
menu-view = View
menu-settings = Settings
action-new = New
action-open = Open…
action-save = Save
action-save-as = Save as…
action-quit = Quit
action-undo = Undo
action-redo = Redo
action-clear-selection = Clear selection
action-frame = Show whole level
action-portal-folder = Portal folder…
action-push = Push
action-pull = Pull
action-portal-surface = Accepts portals
action-no-portal-surface = Rejects portals
action-place-start = Place start here
action-turn-start = Turn start
action-play = Play
hint-push = Moves the selected faces away and enlarges the room
hint-pull = Brings the selected faces closer and fills the room
hint-portal-surface = Covers the selected faces with concrete
hint-no-portal-surface = Covers the selected faces with metal
hint-place-start = Select one floor face first
hint-play = Compiles the level and opens it in Portal
quality-fast = Fast (test)
quality-final = Final (quality)
quality = Compilation quality
language = Language

## Side panel

panel-level = Level
level-name = Name
level-size = { $cells ->
    [one] { $cells } open block
   *[other] { $cells } open blocks
}
panel-selection = Selection
selection-none = No face selected
selection-count = { $faces ->
    [one] { $faces } face selected
   *[other] { $faces } faces selected
}
panel-problems = Problems
problems-none = The level is ready to play.
panel-controls = Controls
control-select = Click or drag: select faces
control-add = Ctrl + click: add or remove a face
control-wall = Double click: select the whole wall
control-move = Drag the selection or its arrow: push or pull
control-orbit = Right button: turn the camera
control-pan = Middle button or Shift + right button: move the camera
control-zoom = Wheel: zoom
disclaimer = Fan project, not affiliated with Valve.

## Problems in the level

problem-empty = The level has no open space.
problem-out-of-bounds = There is a block too far from the center.
problem-missing-start = The start is missing. Select a floor face and place it.
problem-start-in-solid = The start is inside a solid block.
problem-start-without-floor = The start has no floor under it.
problem-unreachable = There is a space separated from the start.

## Questions

confirm-title = Save the changes?
confirm-text = The changes in “{ $name }” will be lost if you do not save them.
confirm-save = Save
confirm-discard = Don’t save
cancel = Cancel
close = Close
recover-title = Recover the level?
recover-text = The program closed without saving “{ $name }”. An automatic copy was found.
recover-accept = Recover
recover-discard = Delete copy

## Compilation

build-title = Play
build-preparing = Preparing…
build-vbsp = Building the geometry…
build-vvis = Calculating the visibility…
build-vrad = Calculating the lighting…
build-cancelling = Cancelling…
build-cancelled = The compilation was cancelled.
build-done = Done! Portal is opening.
build-hint = If the game was already open, type this in its console:
build-failed = The level could not be compiled.
build-details = Technical details

## Errors

error-open = Could not open the level: { $reason }
error-save = Could not save the level: { $reason }
error-settings = Could not save the settings: { $reason }
error-autosave = The automatic copy failed: { $reason }
error-textures = The textures of the game could not be read, so plain colors are in use. { $reason }
error-steam-not-found = Steam was not found. Choose the Portal folder in the settings.
error-portal-not-found = Portal is not installed in Steam. If it is somewhere else, choose the folder in the settings.
error-not-portal = This is not the Portal folder: { $path }
error-tools-missing = Portal is missing the compile tools. On Linux, set Portal to run with Proton in Steam.
error-no-runner = Neither Proton nor Wine was found. Open Portal once with Proton, or install Wine.
error-system = The system reported an error: { $reason }
error-tool-silent = { $tool } gave no answer, so the result cannot be trusted.
error-tool-failed = { $tool } stopped with an error.
error-install-map = The map could not be copied to Portal: { $reason }
error-launch = The map is ready, but Steam could not be opened: { $reason }
error-wrong-format = This file is not a Super GLaDOS Maker level.
error-newer-version = This level was made by a newer version of the program.
error-malformed = The file is damaged.
diagnostic-leak = The room is not closed, so the game cannot use the map.
diagnostic-material = A texture is missing in the game: { $name }
diagnostic-brush = The solid piece number { $id } has an invalid shape.
diagnostic-limit = The level is larger than the game supports.
