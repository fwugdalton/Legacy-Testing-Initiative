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
action-turn = Rodar
action-connect = Ligar…
action-delete = Eliminar elemento
action-copy = Copiar
action-paste = Colar
action-play = Jogar
hint-push = Afasta as faces selecionadas e aumenta a sala
hint-pull = Aproxima as faces selecionadas e preenche a sala
hint-portal-surface = Reveste as faces selecionadas com parede que aceita portais
hint-no-portal-surface = Reveste as faces selecionadas com metal
hint-connect = Depois clique num botão ou numa porta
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
connection-count = { $count ->
    [one] { $count } ligação
   *[other] { $count } ligações
}
door-open = Sem botões nem recetores, está aberta desde o início.
door-all = Abre enquanto todos os seus botões e recetores estão ativos.
stairs-up = Sem botões nem recetores, está sempre levantada.
stairs-all = Sobe enquanto todos os seus botões e recetores estão ativos.
portal-open = Sem botões nem recetores, está aberto desde o início.
portal-all = Abre enquanto todos os seus botões e recetores estão ativos, e fecha os outros portais fixos da mesma cor.
platform-always = Sem botões nem recetores, vai e volta sem parar.
platform-all = Anda enquanto todos os seus botões e recetores estão ativos, e para onde estiver quando algum deixa de estar.
lift-step = Sem botões nem recetores, sobe quando alguém se põe em cima e desce 3 segundos depois de sair.
lift-all = Sobe enquanto todos os seus botões e recetores estão ativos.
panel-out = Sem botões nem recetores, está sempre estendido.
panel-all = Estende-se enquanto todos os seus botões e recetores estão ativos.
incinerator-open = Sem botões nem recetores, a tampa está sempre aberta.
incinerator-all = A tampa abre enquanto todos os seus botões e recetores estão ativos.
incinerator-burns = O primeiro cubo que queima ativa para sempre tudo o que estiver ligado a ele.
countdown-time = Tempo que conta
countdown-always = Sem botões, começa com o nível.
countdown-all = Começa uma só vez, quando todos os seus botões estiverem ativos, e não para.
countdown-ends = Quando chega a zero, ativa para sempre tudo o que estiver ligado a ela.
rocket-turret-on = Sem botões nem recetores, está sempre ligada.
rocket-turret-all = Está ligada enquanto todos os seus botões e recetores estão ativos.
panel-reach = Distância que avança
lift-glass = Vidro
lift-concrete = Parede que aceita portais
lift-height = Altura a que sobe
pane-length = Até onde vai
sign-number = Número
picture-shows = O que mostra
picture-arrow = Seta
picture-box-dispenser = Cubo largado
picture-box-hurt = Cuidado com a queda de cubos
picture-cake = Bolo
picture-catcher = Recetor de esferas
picture-energy-ball = Cuidado com as esferas de energia
picture-companion-cube = Companion Cube
picture-broken-heart = Adeus, Companion Cube
picture-incinerator = Incinerador
picture-toxic = Líquido tóxico
picture-turret = Sentinela
picture-fling-1 = Impulso: salto
picture-fling-2 = Impulso: voo
picture-midair-1 = Portal no ar: disparo
picture-midair-2 = Portal no ar: queda
picture-fountain = Não beber
picture-dots-1 = 1 ponto
picture-dots-2 = 2 pontos
picture-dots-3 = 3 pontos
picture-dots-4 = 4 pontos
lift-blocks = { $blocks ->
    [one] { $blocks } bloco
   *[other] { $blocks } blocos
}
connect-hint = Clique num dos elementos verdes para o ligar ou desligar. Esc cancela.
button-time = Tempo que fica premido
button-forever = Para sempre
button-seconds = { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
}
panel-elements = Elementos
elements-hint = Arraste um elemento para a sala, ou selecione uma ou mais faces e clique no elemento.
element-start = Início
element-entrance = Elevador de entrada
element-exit = Saída
element-door = Porta
element-floor-button = Botão de chão
element-pedestal-button = Botão de pedestal
element-cube = Cubo de armazenamento
element-companion-cube = Companion Cube
element-cube-dropper = Dispensador de cubos
element-blue-gun-pedestal = Pedestal: portal azul
element-full-gun-pedestal = Pedestal: dois portais
element-emancipation-grid = Grelha de emancipação
element-ball-launcher = Lançador de esferas de energia
element-ball-catcher = Recetor de esferas de energia
element-stairs = Escada móvel
element-blue-portal = Portal fixo: azul
element-orange-portal = Portal fixo: laranja
element-platform = Plataforma móvel
element-lift = Plataforma elevatória
element-panel = Painel ou pilar móvel
element-goo = Líquido tóxico
element-incinerator = Incinerador
element-turret = Sentinela
element-rocket-turret = Sentinela de foguetes
element-security-camera = Câmara de segurança
element-glass = Vidro
element-grate = Grade metálica
element-catwalk = Passadiço
element-ramp = Rampa
element-chamber-sign = Número da câmara
element-exit-sign = Placa de saída
element-picture = Imagem ou aviso
element-countdown = Contagem decrescente
fit-entrance = O elevador de entrada precisa de uma parede com chão à frente e de blocos sólidos atrás: 3 de largura, 3 de profundidade e 2 de altura, mais o chão.
fit-exit = A saída precisa de uma parede com chão à frente e de blocos sólidos atrás: 3 de largura, 4 de profundidade e 3 de altura, mais o chão.
fit-door = A porta precisa de um corredor com um bloco de largura e um de altura.
fit-cube-dropper = O dispensador de cubos precisa de um teto com dois blocos sólidos por cima.
fit-emancipation-grid = A grelha de emancipação precisa de paredes dos dois lados, a 8 blocos de distância no máximo, e de nada mais no caminho. R roda-a.
fit-ball-launcher = O lançador precisa de uma face livre de uma parede, do chão ou do teto.
fit-ball-catcher = O recetor precisa de uma face livre com um bloco sólido atrás.
fit-stairs = A escada precisa de dois blocos de chão livres seguidos, terreno sólido por baixo e um bloco livre por cima.
fit-portal = O portal precisa de uma face livre que aceite portais.
fit-platform = A plataforma precisa de uma parede livre com outra à frente, pelo menos dois blocos entre elas e um bloco livre por cima de todo o caminho.
fit-lift = A plataforma elevatória precisa de um chão livre, de blocos livres por cima até onde sobe e mais um, e de terreno sólido por baixo com mais um bloco de profundidade do que sobe.
fit-panel = Um painel precisa de uma parede e um pilar precisa de um chão, com blocos livres à frente até onde avança e blocos sólidos atrás, mais um do que essa distância.
fit-goo = O líquido tóxico precisa de uma face do chão livre com terreno sólido por baixo.
fit-incinerator = O incinerador precisa de quatro blocos de chão livres em quadrado, com dois blocos sólidos por baixo de cada um.
fit-floor = Este elemento precisa de uma face do chão livre.
fit-wall = Este elemento precisa de uma face de parede livre.
fit-pane = O vidro e as grades precisam de uma face livre. Ficam numa das bordas dela e precisam de blocos livres à frente até onde vão. R muda a borda.
fit-catwalk = Um passadiço sai de uma parede e precisa de dois blocos livres de altura em todo o seu comprimento.
fit-chamber-sign = Um número de câmara precisa de dois blocos de parede livres, um por cima do outro.
fit-face = Pode ficar em qualquer face livre.
starting-gun = Portal gun no início
gun-none = Nenhuma
gun-blue = Só o portal azul
gun-full = Os dois portais
panel-problems = Problemas
problems-none = O nível está pronto a jogar.
panel-controls = Controlos
control-select = Clicar ou arrastar: selecionar faces
control-add = Ctrl + clique: juntar ou retirar uma face
control-wall = Duplo clique: selecionar a parede inteira
control-move = Arrastar a seleção ou a seta: empurrar ou puxar
control-carry = Arrastar um elemento: movê-lo
control-turn = Duplo clique numa sentinela e arrastar o anel: rodá-la. Shift: de 45° em 45°
control-connect = C e clique: ligar ou desligar um botão e uma porta
control-keys = Delete: eliminar o elemento. R: rodá-lo
control-copy = Ctrl + C, Ctrl + V: copiar e colar na face selecionada
control-style = Clique direito numa plataforma elevatória: escolher vidro ou parede
control-orbit = Botão direito: rodar a câmara
control-pan = Botão do meio ou Shift + botão direito: mover a câmara
control-zoom = Roda do rato: aproximar ou afastar
disclaimer = Projeto de fãs, sem ligação à Valve.

## Problemas no nível

problem-empty = O nível não tem nenhum espaço aberto.
problem-out-of-bounds = Há um bloco demasiado longe do centro.
problem-missing-start = Falta o início. Arraste um início ou um elevador de entrada para a sala.
problem-missing-exit = Não há saída. Pode testar o nível, mas ele não termina.
problem-unconnected = Há um botão que não está ligado a nada.
problem-unconnected-catcher = Há um recetor de esferas que não está ligado a nada.
problem-too-few-launchers = Há mais recetores de esferas do que lançadores, e cada lançador só enche um.
problem-too-many-open-portals = Há vários portais fixos da mesma cor abertos desde o início, mas o jogo só usa um. Ligue os outros a botões.
problem-unpaired-portal = Um portal fixo não leva a lado nenhum: nada abre a outra cor.
problem-too-many-lights = As ligações precisam de mais luzes do que o jogo suporta. Encurte ou retire algumas.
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
