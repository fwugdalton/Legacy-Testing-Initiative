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
action-place-start = Поставить старт здесь
action-turn-start = Повернуть старт
action-play = Играть
hint-push = Отодвигает выбранные грани и расширяет комнату
hint-pull = Придвигает выбранные грани и заполняет комнату
hint-portal-surface = Покрывает выбранные грани бетоном
hint-no-portal-surface = Покрывает выбранные грани металлом
hint-place-start = Сначала выберите одну грань пола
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
panel-problems = Проблемы
problems-none = Уровень готов к игре.
panel-controls = Управление
control-select = Щелчок или перетаскивание: выбрать грани
control-add = Ctrl + щелчок: добавить или убрать грань
control-wall = Двойной щелчок: выбрать всю стену
control-move = Тянуть выделение или стрелку: сдвинуть грани
control-orbit = Правая кнопка: вращать камеру
control-pan = Средняя кнопка или Shift + правая: двигать камеру
control-zoom = Колесо: масштаб
disclaimer = Фанатский проект, не связан с Valve.

## Проблемы уровня

problem-empty = На уровне нет открытого пространства.
problem-out-of-bounds = Есть блок слишком далеко от центра.
problem-missing-start = Нет старта. Выберите грань пола и поставьте его.
problem-start-in-solid = Старт находится внутри сплошного блока.
problem-start-without-floor = Под стартом нет пола.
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
