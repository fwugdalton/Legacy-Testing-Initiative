# Textos da interface em português (Portugal).

app-title = Super GLaDOS Maker
untitled = Sem título

## Menus e ferramentas

menu-file = Ficheiro
menu-edit = Editar
menu-view = Ver
menu-settings = Definições
action-new = Novo
action-open = Abrir…
action-save = Guardar
action-save-as = Guardar como…
action-quit = Sair
action-undo = Anular
action-redo = Refazer
action-clear-selection = Limpar seleção
action-frame = Mostrar o nível inteiro
action-portal-folder = Pasta do Portal…
action-push = Empurrar
action-pull = Puxar
action-portal-surface = Aceita portais
action-no-portal-surface = Rejeita portais
action-place-start = Colocar o início aqui
action-turn-start = Rodar o início
action-play = Jogar
hint-push = Afasta as faces selecionadas e aumenta a sala
hint-pull = Aproxima as faces selecionadas e preenche a sala
hint-portal-surface = Reveste as faces selecionadas com betão
hint-no-portal-surface = Reveste as faces selecionadas com metal
hint-place-start = Selecione primeiro uma face do chão
hint-play = Compila o nível e abre-o no Portal
quality-fast = Rápida (teste)
quality-final = Final (qualidade)
quality = Qualidade da compilação
language = Idioma

## Painel lateral

panel-level = Nível
level-name = Nome
level-size = { $cells ->
    [one] { $cells } bloco aberto
   *[other] { $cells } blocos abertos
}
panel-selection = Seleção
selection-none = Nenhuma face selecionada
selection-count = { $faces ->
    [one] { $faces } face selecionada
   *[other] { $faces } faces selecionadas
}
panel-problems = Problemas
problems-none = O nível está pronto a jogar.
panel-controls = Controlos
control-select = Clicar ou arrastar: selecionar faces
control-add = Ctrl + clique: juntar ou retirar uma face
control-wall = Duplo clique: selecionar a parede inteira
control-move = Arrastar a seleção ou a seta: empurrar ou puxar
control-orbit = Botão direito: rodar a câmara
control-pan = Botão do meio ou Shift + botão direito: mover a câmara
control-zoom = Roda do rato: aproximar ou afastar
disclaimer = Projeto de fãs, sem ligação à Valve.

## Problemas no nível

problem-empty = O nível não tem nenhum espaço aberto.
problem-out-of-bounds = Há um bloco demasiado longe do centro.
problem-missing-start = Falta o início. Selecione uma face do chão e coloque-o.
problem-start-in-solid = O início está dentro de um bloco sólido.
problem-start-without-floor = O início não tem chão por baixo.
problem-unreachable = Há um espaço separado do início.

## Perguntas

confirm-title = Guardar as alterações?
confirm-text = As alterações em “{ $name }” perdem-se se não as guardar.
confirm-save = Guardar
confirm-discard = Não guardar
cancel = Cancelar
close = Fechar
recover-title = Recuperar o nível?
recover-text = O programa fechou sem guardar “{ $name }”. Foi encontrada uma cópia automática.
recover-accept = Recuperar
recover-discard = Eliminar a cópia

## Compilação

build-title = Jogar
build-preparing = A preparar…
build-vbsp = A construir a geometria…
build-vvis = A calcular a visibilidade…
build-vrad = A calcular a iluminação…
build-cancelling = A cancelar…
build-cancelled = A compilação foi cancelada.
build-done = Pronto! O Portal está a abrir.
build-hint = Se o jogo já estava aberto, escreva isto na consola:
build-failed = Não foi possível compilar o nível.
build-details = Detalhes técnicos

## Erros

error-open = Não foi possível abrir o nível: { $reason }
error-save = Não foi possível guardar o nível: { $reason }
error-settings = Não foi possível guardar as definições: { $reason }
error-autosave = A cópia automática falhou: { $reason }
error-textures = Não foi possível ler as texturas do jogo, por isso são usadas cores simples. { $reason }
error-steam-not-found = A Steam não foi encontrada. Escolha a pasta do Portal nas definições.
error-portal-not-found = O Portal não está instalado na Steam. Se estiver noutro local, escolha a pasta nas definições.
error-not-portal = Esta não é a pasta do Portal: { $path }
error-tools-missing = Faltam as ferramentas de compilação no Portal. No Linux, configure o Portal na Steam para usar o Proton.
error-no-runner = Não foi encontrado o Proton nem o Wine. Abra o Portal uma vez com o Proton ou instale o Wine.
error-system = O sistema comunicou um erro: { $reason }
error-tool-silent = O { $tool } não deu resposta, por isso o resultado não é de confiança.
error-tool-failed = O { $tool } parou com um erro.
error-install-map = Não foi possível copiar o mapa para o Portal: { $reason }
error-launch = O mapa está pronto, mas não foi possível abrir a Steam: { $reason }
error-wrong-format = Este ficheiro não é um nível do Super GLaDOS Maker.
error-newer-version = Este nível foi feito por uma versão mais recente do programa.
error-malformed = O ficheiro está danificado.
diagnostic-leak = A sala não está fechada, por isso o jogo não pode usar o mapa.
diagnostic-material = Falta uma textura no jogo: { $name }
diagnostic-brush = A peça sólida número { $id } tem uma forma inválida.
diagnostic-limit = O nível é maior do que o jogo suporta.
