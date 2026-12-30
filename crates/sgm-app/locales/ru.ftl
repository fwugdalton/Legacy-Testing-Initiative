# Тексты интерфейса на русском языке.

app-title = Super GLaDOS Maker
untitled = Без названия

## Меню и инструменты

menu-file = Файл
menu-edit = Правка
menu-view = Вид
menu-settings = Настройки
action-new = Создать
action-open = Открыть…
action-save = Сохранить
action-save-as = Сохранить как…
action-quit = Выход
action-undo = Отменить
action-redo = Повторить
action-clear-selection = Снять выделение
action-frame = Показать весь уровень
action-portal-folder = Папка Portal…
action-push = Отодвинуть
action-pull = Придвинуть
action-portal-surface = Для порталов
action-no-portal-surface = Без порталов
action-turn = Повернуть
action-connect = Соединить…
action-delete = Удалить элемент
action-copy = Копировать
action-paste = Вставить
action-play = Играть
hint-push = Отодвигает выбранные грани и расширяет комнату
hint-pull = Придвигает выбранные грани и заполняет комнату
hint-portal-surface = Покрывает выбранные грани бетоном
hint-no-portal-surface = Покрывает выбранные грани металлом
hint-connect = Затем нажмите на кнопку или дверь
hint-play = Компилирует уровень и открывает его в Portal
quality-fast = Быстро (проверка)
quality-final = Финал (качество)
quality = Качество компиляции
language = Язык

## Боковая панель

panel-level = Уровень
level-name = Название
level-size = { $cells ->
    [one] { $cells } открытый блок
    [few] { $cells } открытых блока
   *[many] { $cells } открытых блоков
}
panel-selection = Выделение
selection-none = Ничего не выбрано
selection-count = { $faces ->
    [one] Выбрана { $faces } грань
    [few] Выбрано { $faces } грани
   *[many] Выбрано { $faces } граней
}
connection-count = { $count ->
    [one] { $count } соединение
    [few] { $count } соединения
   *[other] { $count } соединений
}
door-open = Без кнопок и приёмников дверь открыта с самого начала.
door-all = Открыта, пока активны все её кнопки и приёмники.
stairs-up = Без кнопок и приёмников лестница всегда поднята.
stairs-all = Поднята, пока активны все её кнопки и приёмники.
portal-open = Без кнопок и приёмников портал открыт с самого начала.
portal-all = Открыт, пока активны все его кнопки и приёмники, и закрывает другие постоянные порталы того же цвета.
platform-always = Без кнопок и приёмников ездит туда и обратно без остановки.
platform-all = Едет, пока активны все её кнопки и приёмники, иначе останавливается на месте.
lift-step = Без кнопок и приёмников поднимается, когда на неё встают, и опускается через 3 секунды после того, как с неё сойдут.
lift-all = Поднята, пока активны все её кнопки и приёмники.
panel-out = Без кнопок и приёмников всегда выдвинута.
panel-all = Выдвинута, пока активны все её кнопки и приёмники.
incinerator-open = Без кнопок и приёмников люк всегда открыт.
incinerator-all = Люк открыт, пока активны все его кнопки и приёмники.
incinerator-burns = Первый сожжённый куб навсегда включает всё, что к нему подключено.
countdown-time = Время отсчёта
countdown-always = Без кнопок начинается вместе с уровнем.
countdown-all = Начинается один раз, когда активны все его кнопки, и не останавливается.
countdown-ends = На нуле навсегда включает всё, что к нему подключено.
rocket-turret-on = Без кнопок и приёмников всегда включена.
rocket-turret-all = Включена, пока активны все её кнопки и приёмники.
panel-reach = Расстояние выдвижения
lift-glass = Стекло
lift-concrete = Бетон, принимающий порталы
lift-height = Высота подъёма
pane-length = Длина
sign-number = Номер
picture-shows = Что показывает
picture-arrow = Стрелка
picture-box-dispenser = Падающий куб
picture-box-hurt = Осторожно, падают кубы
picture-cake = Торт
picture-catcher = Приёмник шаров
picture-energy-ball = Осторожно, энергетические шары
picture-companion-cube = Куб-компаньон
picture-broken-heart = Прощай, куб-компаньон
picture-incinerator = Мусоросжигатель
picture-toxic = Токсичная жидкость
picture-turret = Турель
picture-fling-1 = Разгон: прыжок
picture-fling-2 = Разгон: полёт
picture-midair-1 = Портал в воздухе: выстрел
picture-midair-2 = Портал в воздухе: падение
picture-fountain = Не пить
picture-dots-1 = 1 точка
picture-dots-2 = 2 точки
picture-dots-3 = 3 точки
picture-dots-4 = 4 точки
lift-blocks = { $blocks ->
    [one] { $blocks } блок
    [few] { $blocks } блока
   *[other] { $blocks } блоков
}
connect-hint = Щёлкните один из зелёных элементов, чтобы соединить или разъединить. Esc — отмена.
button-time = Сколько остаётся нажатой
button-forever = Навсегда
button-seconds = { $seconds ->
    [one] { $seconds } секунда
    [few] { $seconds } секунды
   *[other] { $seconds } секунд
}
panel-elements = Элементы
elements-hint = Перетащите элемент в комнату или выберите одну или несколько граней и нажмите на элемент.
element-start = Начало
element-entrance = Входной лифт
element-exit = Выход
element-door = Дверь
element-floor-button = Напольная кнопка
element-pedestal-button = Кнопка на стойке
element-cube = Грузовой куб
element-companion-cube = Куб-компаньон
element-cube-dropper = Раздатчик кубов
element-blue-gun-pedestal = Пьедестал: синий портал
element-full-gun-pedestal = Пьедестал: оба портала
element-emancipation-grid = Эмансипационная решётка
element-ball-launcher = Излучатель энергетических шаров
element-ball-catcher = Приёмник энергетических шаров
element-stairs = Выдвижная лестница
element-blue-portal = Постоянный портал: синий
element-orange-portal = Постоянный портал: оранжевый
element-platform = Движущаяся платформа
element-lift = Подъёмная платформа
element-panel = Подвижная панель или колонна
element-goo = Токсичная жидкость
element-incinerator = Мусоросжигатель
element-turret = Турель
element-rocket-turret = Ракетная турель
element-security-camera = Камера наблюдения
element-glass = Стекло
element-grate = Металлическая решётка
element-catwalk = Мостик
element-ramp = Пандус
element-chamber-sign = Номер камеры
element-exit-sign = Указатель выхода
element-picture = Рисунок или предупреждение
element-countdown = Обратный отсчёт
fit-entrance = Входному лифту нужна стена с полом перед ней и сплошные блоки за ней: 3 в ширину, 3 в глубину и 2 в высоту, а также пол.
fit-exit = Выходу нужна стена с полом перед ней и сплошные блоки за ней: 3 в ширину, 4 в глубину и 3 в высоту, а также пол.
fit-door = Двери нужен коридор шириной и высотой в один блок.
fit-cube-dropper = Раздатчику кубов нужен потолок с двумя сплошными блоками над ним.
fit-emancipation-grid = Эмансипационной решётке нужны стены с обеих сторон, не дальше 8 блоков друг от друга, и ничего другого на пути. R поворачивает её.
fit-ball-launcher = Излучателю нужна свободная грань стены, пола или потолка.
fit-ball-catcher = Приёмнику нужна свободная грань с твёрдым блоком за ней.
fit-stairs = Лестнице нужны два свободных блока пола подряд, твёрдая порода под ними и свободный блок над ними.
fit-portal = Порталу нужна свободная грань, на которой можно открывать порталы.
fit-platform = Платформе нужна свободная стена с другой стеной напротив, не меньше двух блоков между ними и свободный блок над всем путём.
fit-lift = Подъёмной платформе нужны свободный пол, свободные блоки над ним до высоты подъёма и ещё один, а под ним твёрдая порода на один блок глубже высоты подъёма.
fit-panel = Панели нужна стена, а колонне — пол, со свободными блоками впереди на всё расстояние выдвижения и твёрдыми блоками позади, на один больше.
fit-goo = Токсичной жидкости нужна свободная грань пола с твёрдой породой под ней.
fit-incinerator = Мусоросжигателю нужны четыре свободных блока пола квадратом и по два твёрдых блока под каждым из них.
fit-floor = Этому элементу нужна свободная грань пола.
fit-wall = Этому элементу нужна свободная грань стены.
fit-pane = Стеклу и решётке нужна свободная грань. Они стоят на одном из её краёв, и перед ней нужны свободные блоки на всю длину. R меняет край.
fit-catwalk = Мостик выходит из стены, и по всей его длине нужны два свободных блока в высоту.
fit-chamber-sign = Номеру камеры нужны два свободных блока стены, один над другим.
fit-face = Можно поставить на любую свободную грань.
starting-gun = Портальная пушка в начале
gun-none = Нет
gun-blue = Только синий портал
gun-full = Оба портала
panel-problems = Проблемы
problems-none = Уровень готов к игре.
panel-controls = Управление
control-select = Щелчок или перетаскивание: выбрать грани
control-add = Ctrl + щелчок: добавить или убрать грань
control-wall = Двойной щелчок: выбрать всю стену
control-move = Тянуть выделение или стрелку: сдвинуть грани
control-carry = Перетащить элемент: переместить его
control-turn = Двойной щелчок по турели и тянуть её кольцо: повернуть. Shift: шаг 45°
control-connect = C и щелчок: соединить кнопку с дверью или разъединить их
control-keys = Delete: удалить элемент. R: повернуть его
control-copy = Ctrl + C, Ctrl + V: копировать и вставить на выбранную грань
control-style = Правый щелчок по подъёмной платформе: выбрать стекло или бетон
control-orbit = Правая кнопка: вращать камеру
control-pan = Средняя кнопка или Shift + правая: двигать камеру
control-zoom = Колесо: масштаб
disclaimer = Фанатский проект, не связан с Valve.

## Проблемы уровня

problem-empty = На уровне нет открытого пространства.
problem-out-of-bounds = Есть блок слишком далеко от центра.
problem-missing-start = Нет начала. Перетащите в комнату начало или входной лифт.
problem-missing-exit = Нет выхода. Уровень можно проверить, но он не закончится.
problem-unconnected = Есть кнопка, которая ни с чем не соединена.
problem-unconnected-catcher = Есть приёмник шаров, который ни с чем не соединён.
problem-too-few-launchers = Приёмников шаров больше, чем излучателей, а каждый излучатель заполняет только один.
problem-too-many-open-portals = С самого начала открыто несколько постоянных порталов одного цвета, но игра использует только один. Соедините остальные с кнопками.
problem-unpaired-portal = Постоянный портал никуда не ведёт: портал другого цвета ничто не открывает.
problem-too-many-lights = Для соединений нужно больше огней, чем поддерживает игра. Сократите или уберите некоторые.
problem-unreachable = Есть пространство, отделённое от старта.

## Вопросы

confirm-title = Сохранить изменения?
confirm-text = Изменения в «{ $name }» пропадут, если их не сохранить.
confirm-save = Сохранить
confirm-discard = Не сохранять
cancel = Отмена
close = Закрыть
recover-title = Восстановить уровень?
recover-text = Программа закрылась, не сохранив «{ $name }». Найдена автоматическая копия.
recover-accept = Восстановить
recover-discard = Удалить копию

## Компиляция

build-title = Игра
build-preparing = Подготовка…
build-vbsp = Построение геометрии…
build-vvis = Расчёт видимости…
build-vrad = Расчёт освещения…
build-cancelling = Отмена…
build-cancelled = Компиляция отменена.
build-done = Готово! Portal открывается.
build-hint = Если игра уже была открыта, введите это в её консоли:
build-failed = Не удалось скомпилировать уровень.
build-details = Технические подробности

## Ошибки

error-open = Не удалось открыть уровень: { $reason }
error-save = Не удалось сохранить уровень: { $reason }
error-settings = Не удалось сохранить настройки: { $reason }
error-autosave = Не удалось создать автоматическую копию: { $reason }
error-textures = Не удалось прочитать текстуры игры, поэтому используются простые цвета. { $reason }
error-steam-not-found = Steam не найден. Укажите папку Portal в настройках.
error-portal-not-found = Portal не установлен в Steam. Если он в другом месте, укажите папку в настройках.
error-not-portal = Это не папка Portal: { $path }
error-tools-missing = В Portal нет инструментов компиляции. В Linux настройте запуск Portal через Proton в Steam.
error-no-runner = Не найден ни Proton, ни Wine. Запустите Portal один раз через Proton или установите Wine.
error-system = Система сообщила об ошибке: { $reason }
error-tool-silent = { $tool } не ответил, поэтому результату нельзя доверять.
error-tool-failed = { $tool } остановился с ошибкой.
error-install-map = Не удалось скопировать карту в Portal: { $reason }
error-launch = Карта готова, но не удалось открыть Steam: { $reason }
error-wrong-format = Этот файл не является уровнем Super GLaDOS Maker.
error-newer-version = Этот уровень создан в более новой версии программы.
error-malformed = Файл повреждён.
diagnostic-leak = Комната не замкнута, поэтому игра не может использовать карту.
diagnostic-material = В игре нет текстуры: { $name }
diagnostic-brush = Сплошной элемент номер { $id } имеет недопустимую форму.
diagnostic-limit = Уровень больше, чем поддерживает игра.
