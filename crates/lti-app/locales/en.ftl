# English texts of the interface.
# Every file in this folder must have the same messages and the same variables.

app-title = Legacy Testing Initiative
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
action-export = Finish and export…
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
action-turn = Turn
action-connect = Connect…
action-delete = Delete element
action-copy = Copy
action-paste = Paste
action-play = Play
hint-push = Moves the selected faces away and enlarges the room
hint-pull = Brings the selected faces closer and fills the room
hint-portal-surface = Covers the selected faces with concrete
hint-no-portal-surface = Covers the selected faces with metal
hint-connect = Then click a button or a door
hint-play = Compiles the level and opens it in Portal
quality-fast = Fast (test)
quality-final = Final (quality)
quality = Compilation quality
language = Language
light-mode = Light mode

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
connection-count = { $count ->
    [one] { $count } connection
   *[other] { $count } connections
}
door-open = Without buttons or catchers, it is open from the start.
door-all = Opens while all its buttons and catchers are active.
stairs-up = Without buttons or catchers, they are always up.
stairs-all = They rise while all their buttons and catchers are active.
portal-open = Without buttons or catchers, it is open from the start.
portal-all = Opens while all its buttons and catchers are active, and closes the other fixed portals of its color.
platform-always = Without buttons or catchers, it never stops going back and forth.
platform-all = Moves while all its buttons and catchers are active, and stops where it is when they are not.
lift-step = Without buttons or catchers, it goes up when somebody steps on it, and down 3 seconds after they leave.
lift-all = Rises while all its buttons and catchers are active.
lift-step-down = It starts up. Without buttons or catchers, it goes down when somebody steps on it, and up 3 seconds after they leave.
grid-on = Without buttons or catchers, it is always on.
grid-all = It is on while all its buttons and catchers are active.
starts-active = It starts active, and is off while all its buttons and catchers are active.
panel-out = Without buttons or catchers, it is always out.
panel-all = Comes out while all its buttons and catchers are active.
angled-panel-up = Without buttons or catchers, it is always raised.
angled-panel-all = Rises while all of its buttons and catchers are active.
flip-panel-all = Turns around and shows the other surface while all of its buttons and catchers are active. It starts with the surface of its face: use P or "Portals allowed".
panel-tilt = Slope
incinerator-open = Without buttons or catchers, the hatch is always open.
incinerator-all = The hatch opens while all its buttons and catchers are active.
incinerator-burns = The first cube it burns activates everything it is connected to, for good.
countdown-time = Time it counts
countdown-always = Without buttons, it starts with the level.
countdown-all = It starts once, when all its buttons are active, and does not stop.
countdown-ends = When it gets to zero, it activates everything it is connected to, for good.
rocket-turret-on = Without buttons or catchers, it is always on.
rocket-turret-all = It is on while all its buttons and catchers are active.
panel-reach = Distance it comes out
piston-pillar = Pillar
piston-panel = Panel
cube-type = Cube type
cube-storage = Weighted storage cube
cube-companion = Weighted companion cube
cube-sphere = Sphere
hazard-type = Hazard type
hazard-laser = Laser field
hazard-force = Force field
dropper-enabled = Dropper enabled
dropper-drops = Drop the first cube when the player enters
dropper-respawns = Replace the cube automatically
dropper-all = With buttons or catchers, it destroys its cube and drops another one each time all of them become active.
light-white = White light
light-orange = Orange light
wall-concrete = Concrete
wall-metal = Metal
wall-height = Height
lift-height = Height it goes up
window-size = Size of the window
window-small = Less than one block
window-one = One block
window-two = Two blocks
sign-number = Chamber number
lift-blocks = { $blocks ->
    [one] { $blocks } block
   *[other] { $blocks } blocks
}
menu-item = ITEM
menu-surface = SURFACE
menu-idle = Connection missing: nothing activates it.
menu-portals = Portals allowed
menu-trace = Connection visibility
trace-lights = Line of lights
trace-sign = Signage
trace-hidden = None
start-open = Start open
start-out = Start extended
start-on = Start enabled
connect-hint = Click one of the green elements to connect or disconnect it. Esc cancels.
button-time = Time it stays down
button-forever = Forever
button-seconds = { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
panel-elements = Elements
elements-hint = Drag an element into the room, or select one or more faces and click the element.
element-start = Start
element-entrance = Entrance elevator
element-exit = Exit
element-door = Door
element-floor-button = Floor button
element-pedestal-button = Pedestal button
element-cube = Cube
element-cube-dropper = Cube dropper
element-blue-gun-pedestal = Pedestal: blue portal
element-full-gun-pedestal = Pedestal: both portals
element-emancipation-grid = Emancipation grid
element-ball-launcher = High energy pellet launcher
element-ball-catcher = High energy pellet catcher
element-stairs = Rising stairs
element-blue-portal = Fixed portal: blue
element-orange-portal = Fixed portal: orange
element-platform = Moving platform
element-lift = Lift
element-panel = Moving panel or pillar
element-angled-panel = Angled panel
element-goo = Toxic goo
element-incinerator = Incinerator
element-turret = Turret
element-rocket-turret = Rocket turret
element-security-camera = Security camera
element-glass = Glass
element-grate = Grate
element-ramp = Ramp
element-countdown = Countdown
element-observation-room = Observation room
element-light-hole = Light hole
element-holed-wall = Wall with a hole
element-flip-panel = Flip panel
element-diagonal-wall = Diagonal wall
fit-entrance = The entrance elevator needs a wall with floor in front, and solid blocks behind it: 3 wide, 5 deep and 2 high, plus the floor.
fit-exit = The exit needs a wall with floor in front, and solid blocks behind it: 3 wide, 4 deep and 3 high, plus the floor.
fit-door = The door needs a corridor one block wide and one block high.
fit-cube-dropper = The cube dropper needs a ceiling with two solid blocks above it.
fit-emancipation-grid = The emancipation grid goes on the floor or on a wall. It needs walls on both sides of each row, at most 8 blocks apart, and nothing else in its way. Ctrl + R turns it.
fit-ball-launcher = The launcher needs a free face of a wall, a floor or a ceiling.
fit-ball-catcher = The catcher needs a free face with a solid block behind.
fit-stairs = The stairs need two free blocks of floor in a row, solid ground below them and one free block above.
fit-portal = The portal needs a free face that accepts portals.
fit-platform = The platform needs a free wall with another one across from it, at least two blocks between them, and a free block above all the way.
fit-lift = The lift needs a free piece of floor, free blocks above it up to where it goes and one more, and solid ground below one block deeper than it goes up.
fit-panel = A pillar or a panel needs a free face, with free blocks in front as far as it comes out and solid blocks behind, one more than that.
fit-angled-panel = An angled panel needs a free face of a floor or a wall with a solid block behind it. The other mouse button on it turns it into a ramp. Ctrl + R changes the edge that rises.
fit-goo = Toxic goo needs a free face of a floor or a wall. It fills everything around at that height and below it.
fit-incinerator = An incinerator needs four free blocks of floor in a square, with two solid blocks below each one.
fit-floor = This element needs a free floor face.
fit-wall = This element needs a free wall face.
fit-pane = Glass and grates need a free face. They stand on one of its edges and need free blocks in front as far as they go. Ctrl + R changes the edge.
fit-observation-room = An observation room needs a free wall face with two solid blocks behind it, and as many above those. The largest window takes two faces side by side. The other mouse button on it chooses the size.
fit-light-hole = A light hole needs a free face of a wall or ceiling, of concrete or metal, with a solid block behind it. It goes in the middle of the face. The other mouse button on it chooses the color.
fit-holed-wall = A wall with a hole needs a free face. It stands on it and needs free blocks in front as far as it goes. The gray diamond chooses its place in the block, Ctrl + R turns it, and the other mouse button on it chooses concrete or metal.
fit-flip-panel = A flip panel needs a free face with a solid block behind it. It starts with the surface of the face and shows the other one when it is activated.
fit-diagonal-wall = A diagonal wall needs a free floor face and free blocks above it up to its height. Ctrl + R changes its corner, and the other mouse button on it chooses concrete or metal.
starting-gun = Portal gun at the start
gun-none = None
gun-blue = Blue portal only
gun-full = Both portals
level-music = Music
music-none = No music
panel-problems = Problems
problems-none = The level is ready to play.
panel-controls = Controls
control-select = Click or drag: select faces
control-add = Ctrl + click: add or remove a face
control-wall = Double click: select the whole wall
control-volume = Drag from one wall to another: select a volume. Its two round corners adjust it
control-move = Drag the border of the selection, or Space + drag: push or pull
control-amount = + and -: add or remove blocks
control-paint = P: accept or reject portals. O: invert each face
control-carry = Drag an element: move it. Ctrl: duplicate it. Alt: put it on the hidden walls
control-turn = Click a turret, then drag the slider ahead of it: turn it. Shift: steps of 45°
control-arrows = Click any other element, then drag its wheel: choose where it looks
control-ends = Drag the ends of the selected element: change how far a lift or a pillar goes (the ball is where it starts), how large glass, a grate, a wall with a hole or a diagonal wall is, or the height of a grid
control-spot = Drag the gray diamond of the selected element: choose its place in the block
control-connect = K, then click: connect or disconnect a button and a door
control-keys = Delete: remove the element. Ctrl + R: turn it
control-copy = Ctrl + C, Ctrl + V: copy and paste on the selected face
control-style = Right click: options of the element and of the surface
control-orbit = Drag the background, right button, or Q, E, R and F: turn the camera
control-pan = Middle button, Shift + right button, or W, A, S and D: move the camera
control-zoom = Wheel: zoom. Home: reset the camera
disclaimer = Fan project, not affiliated with Valve.

## Problems in the level

problem-empty = The level has no open space.
problem-out-of-bounds = There is a block too far from the center.
problem-missing-start = The start is missing. Drag a start or an entrance elevator into the room.
problem-missing-exit = There is no exit. You can test the level, but it will not end.
problem-dark = There is no observation room or light hole, so the level is dark. They are what lights it up.
problem-unconnected = A button is not connected to anything.
problem-unconnected-catcher = There is a pellet catcher that is not connected to anything.
problem-submerged = There is an element under toxic goo. Only glass, grates, walls with a hole and emancipation grids can be there.
problem-idle = There is an element that starts inactive and that nothing activates. Connect it to a button or make it start active.
problem-too-few-launchers = There are more pellet catchers than launchers, and each launcher only fills one.
problem-too-many-open-portals = Several fixed portals of the same color are open from the start, but the game only uses one. Connect the others to buttons.
problem-unpaired-portal = A fixed portal leads nowhere: nothing opens the other color.
problem-too-many-lights = The connections need more lights than the game supports. Shorten or remove some.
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
build-cubemaps = Making the reflections: Portal opens in a small window and closes by itself…
flashes-title = Epilepsy warning
flashes-text = While it makes the reflections, Portal shows images that flash quickly in a small window. Look away if you are sensitive to flashing light.
build-cancelling = Cancelling…
build-cancelled = The compilation was cancelled.
build-done = Done! Portal is opening.
build-hint = If the game was already open, type this in its console:
export-title = Export
export-done = Done! The map is under “Bonus maps” in your Portal, and in this file:
export-hint = Send it to other people. In Portal, they choose “Bonus maps”, then “Import Bonus Maps…”, and open the file.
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
error-export = The file could not be written: { $reason }
error-launch = The map is ready, but Steam could not be opened: { $reason }
error-wrong-format = This file is not a Legacy Testing Initiative level.
error-newer-version = This level was made by a newer version of the program.
error-malformed = The file is damaged.
diagnostic-leak = The room is not closed, so the game cannot use the map.
diagnostic-material = A texture is missing in the game: { $name }
diagnostic-brush = The solid piece number { $id } has an invalid shape.
diagnostic-limit = The level is larger than the game supports.
diagnostic-reflections = Portal could not make the reflections. The level works, but shiny metal looks black.
