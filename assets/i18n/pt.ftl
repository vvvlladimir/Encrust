### The window's text in Portuguese. A message missing here shows in English, and
### `cargo xtask i18n pt` lists every such one; how to translate: docs/design/i18n.md.

## Shared by many panels

common-already-done = Já feito
common-cancel = Cancelar
common-export = Exportar
error-cannot-hand-over = não foi possível entregar { $name }
error-cannot-open = não foi possível abrir { $path }
error-cannot-read = não foi possível ler { $path }
error-cannot-write = não foi possível gravar { $path }
profiles-delete = Excluir
profiles-edit = Editar
profiles-every = Todos os perfis
profiles-shipped = Um perfil padrão não pode ser excluído.
status-exported = { $path } exportado
status-opened = { $path } aberto
status-saved = { $name } salvo
table-profile = Perfil
unit-deg = °
unit-g = g
unit-ml = ml
unit-g-ml = g/ml
unit-h = h
unit-m = m
unit-mm = mm
unit-mm2 = mm²
unit-mm3 = mm³
unit-mm-min = mm/min
unit-percent = %
unit-um = µm
unit-px = px
unit-s = s
unit-times = ×
value-deg = { $value }°
value-ml = { $value } ml
value-mm = { $value } mm
value-mm-min = { $value } mm/min
value-mm2 = { $value } mm²
value-s = { $value } s
value-um = { $value } µm

## panels/settings/general.rs

general-language = Idioma
general-language-system = Como o sistema ({ $name })
general-language-untranslated = A janela ainda não foi traduzida para o idioma do sistema ({ $tag }), por isso é exibida em inglês.
general-start = Início
general-start-page = Abrir na página inicial
general-start-page-hint = Desativado, o programa abre direto na plataforma.
general-window-size = Lembrar o tamanho da janela
general-appearance = Tema
general-appearance-system = Sistema
general-appearance-light = Claro
general-appearance-dark = Escuro
general-appearance-light-sub = Ardósia e branco
general-appearance-dark-sub = Grafite
general-appearance-now-light = Agora claro
general-appearance-now-dark = Agora escuro
general-appearance-hint = O sistema acompanha a área de trabalho conforme ela muda, e a área de visualização junto.
settings-page-appearance = Aparência
settings-group-help = Ajuda
settings-find = Buscar uma configuração
settings-words-appearance = tema claro escuro sistema idioma interface tamanho escala zoom maior menor movimento animação
settings-words-general = tamanho da janela início página área visualização zoom recuperação salvamento automático cópia falha arquivos fatiados pasta arquivo nome modelo perfis
settings-words-updates = atualização versão lançamento
updates-this-build = Esta é a { $version }
general-viewport = Área de visualização
general-invert-zoom = Rolar para baixo para aproximar
general-recovery = Recuperação
general-autosave = Manter uma cópia de uma plataforma não salva
general-autosave-hint = A cada dois minutos, para que uma plataforma não salva não se perca se o Encrust parar inesperadamente. A cópia é removida ao fechar a janela.
general-motion = Movimento
general-scale = Tamanho da interface
# Under the size chosen, when the screen is too small for the window at it.
general-scale-capped = Esta tela é pequena demais para uma janela maior, por isso ela é exibida em { $percent }.
general-scale-help = O tamanho do texto, dos painéis e dos botões, não do modelo. { $larger } e { $smaller } alteram esse tamanho em qualquer lugar da janela. { $actual } volta ao tamanho do sistema.
general-reduce-motion = Reduzir movimento
general-sliced-files = Arquivos fatiados
general-sliced-dir-system = A janela de salvar abre aqui; se esquecida, onde o sistema a deixou por último.
general-sliced-dir-none = Não escolhida
general-choose-folder = Escolher
general-forget-folder = Esquecer
general-file-name = Nome do arquivo
general-file-name-reset = Voltar ao nome do modelo
general-file-name-example = Atualmente salvo como { $name }
general-file-name-unknown = Não é um marcador, mantido como escrito: { $tags }
general-file-name-help = Como um arquivo fatiado é chamado, com a extensão adicionada e o que nenhum sistema de arquivos aceita transformado em sublinhado: {"{"}model{"}"}, {"{"}ext{"}"} o tipo do arquivo, {"{"}printer{"}"}, {"{"}resin{"}"}, {"{"}layer{"}"} em µm, {"{"}plate{"}"}, {"{"}date{"}"} e {"{"}time{"}"}.
general-profiles = Perfis
general-profiles-nowhere = Este sistema não tem onde guardar seus perfis.
general-profiles-dir = Suas impressoras, resinas e perfis ficam guardados aqui.
general-open-folder = Abrir a pasta

## panels/inspector/cut.rs

cut-plane = Plano
cut-select-model = Selecione um modelo para cortar.
cut-height = Altura
cut-offset = Deslocamento
cut-measured-from-plate = Medido a partir da plataforma.
cut-measured-from-centre = Medido a partir do centro de massa do modelo.
cut-tilt = Inclinação em torno de { $axis }
cut-tilt-note = Gira o plano em torno do ponto onde o eixo o atravessa. Com zero nos dois, o plano fica perpendicular ao eixo.
cut-through = Por três pontos
cut-through-picking = { $left ->
    [one] Escolha mais um ponto
   *[other] Escolha mais { $left } pontos
}
cut-afterwards = Depois
cut-lay-flat = Deitar as metades
cut-lay-flat-note = Cada metade fica apoiada na face deixada pelo corte.
cut-joints = Unir as metades
cut-joints-note = Fixações e alojamentos para as metades colarem de volta no lugar certo.
cut-joint-dowels = Pinos de encaixe
cut-joint-pins = Pinos
cut-joint-magnets = Ímãs
cut-joint-key = Chaveta
cut-joint-dowels-note = Alojamentos nas duas metades e pinos de encaixe impressos ao lado delas, para que as duas faces de corte fiquem planas para os suportes.
cut-joint-pins-note = Os pinos ficam na metade inferior e entram nos alojamentos da superior.
cut-joint-magnets-note = Um alojamento em cada metade para cada ímã de disco, para colá-los dentro.
cut-joint-key-note = Uma lingueta ao redor da face de corte da metade inferior que entra em um sulco na superior, para paredes finas demais para um pino.
cut-joint-frustum = Cones
cut-joint-rod = Vareta metálica
cut-joint-dovetail = Rabo de andorinha
cut-joint-ball = Articulação esférica
cut-joint-frustum-note = Pinos que afinam até a ponta: eles juntam as metades por si só e imprimem sem balanço.
cut-joint-rod-note = Um furo em cada metade para um pedaço de vareta de latão ou um clipe de papel. O encaixe mais forte para um membro fino, onde um pino de resina quebraria.
cut-joint-dovetail-note = Um trilho atravessando a face de corte, mais largo no topo. As metades deslizam uma na outra ao longo dele, entrando pela extremidade aberta do sulco. Apenas para um corte plano.
cut-joint-ball-note = Uma esfera em uma metade é presa em uma cavidade na outra, para que a peça possa ser girada e inclinada.
cut-profile = Perfil
cut-profile-note = O contorno de uma fixação visto ao longo do seu eixo. Qualquer um, exceto o redondo, impede que as metades girem sobre uma única fixação.
cut-profile-round = Redondo
# A circle with one side cut flat, like the letter D.
cut-profile-d = Em forma de D
cut-profile-hexagon = Hexágono
cut-profile-square = Quadrado
cut-profile-triangle = Triângulo
cut-rotation = Rotação
cut-rod-depth = Em cada metade
cut-depth = Profundidade
# How far the sides of a cone lean in.
cut-taper = Conicidade
cut-taper-note = Quanto os lados do cone se inclinam para dentro a partir da vertical.
# How far the sides of a dovetail lean out.
cut-flank = Ângulo lateral
cut-direction = Direção
cut-direction-note = Quanto o trilho é girado a partir do lado mais longo da face de corte.
cut-swing = Inclinação
cut-swing-note = Quanto a peça pode inclinar sobre a esfera. Em 0, ela só gira; acima disso, a face de corte é cortada em ângulo para abrir espaço.
cut-grip = Cavidade
cut-grip-note = Quanto da altura da esfera fica dentro da cavidade. Mais segura melhor, mas é mais difícil de encaixar.
cut-clearance-note = A folga é o espaço de cada lado. Quando a compensação de tolerância da resina está desativada, a folga é reduzida pelos deslocamentos da própria resina, para que o encaixe imprima como definido.
cut-joint-flip = Na metade superior
cut-joint-flip-note = O que ficaria na metade inferior fica na superior. Em um corte por linha, a metade superior é a peça.
cut-place-by-hand = Posicionar manualmente
cut-place-by-hand-note = Clique na emenda para adicionar uma fixação, arraste uma para movê-la, clique em uma com Alt para removê-la. Uma vermelha não cabe onde está e é deixada de fora.
cut-place-by-hand-note-touch = Toque na emenda para adicionar uma fixação e arraste uma para movê-la. Para remover uma, ative “Remover” acima do modelo e toque nela. Uma vermelha não cabe onde está e é deixada de fora.
# $lengths is one length, or several apart by a dot, each with its unit.
cut-rod-length =
    { $count ->
        [one] { $count } peça: { $lengths }
       *[other] { $count } peças: { $lengths }
    }
# One line of a list; $why is one of the four below.
cut-spot-refused = Fixação { $index }: { $why }
cut-spot-off-face = fora da face de corte
cut-spot-at-edge = perto demais da borda
cut-spot-crowded = perto demais de outra
cut-spot-another-ball = esta peça da face de corte já tem uma articulação esférica
cut-spot-shallow = profundidade insuficiente aqui
cut-spot-taken = o encaixe do corte { $cut } está no caminho
cut-per-piece = Por peça
cut-auto-size = Tamanho a partir da face
cut-auto-size-note = Cada peça da face de corte recebe pinos tão largos quanto o espaço permite.
# A reading: the size the pegs came out at when sized from the cut face.
cut-auto-built = Tamanho gerado
# The widest peg's diameter by its length.
cut-auto-built-size = { $diameter } × { $length } mm
cut-diameter = Diâmetro
cut-length = Comprimento
cut-thickness = Espessura
cut-width = Largura
cut-clearance = Folga
cut-keyed = Um mais estreito
cut-keyed-note = Um pino é mais estreito que os demais, para que as metades só se juntem de um jeito.
cut-cutting = Cortando o modelo
cut-cancelled = Corte cancelado
cut-parts = Partes
cut-parts-mark = Marcar uma parte
cut-parts-click = Escolha a parte no modelo
cut-parts-unmark = Limpar a marca
cut-parts-mark-note = Com uma parte marcada, “Dividir” a corta rente onde ela se estreita até o resto do modelo e deixa o resto da superfície como estava.
cut-parts-smallest = Menor parte
cut-parts-smallest-note = Uma peça menor é unida à parte que toca, ou descartada se não tocar nenhuma.
cut-fit-none = O encaixe não cabe aqui
cut-fit-none-why = O modelo será cortado sem ele.
cut-fit-try-key = Tente uma chaveta: ela pode caber.
cut-fit-unjoined = As metades não podem ser unidas aqui
cut-fit-changed = O encaixe será diferente do definido
cut-fit-fewer-why = Não há espaço para as demais.

# Tooltips of the button beside a size at which fewer fixings fit than asked.
cut-fit-take = Definir { $value }, o máximo que cabe
cut-fit-take-all = Definir os dois tamanhos para o máximo que cabe
cut-without-joint = O modelo será cortado sem um encaixe. “Desfazer” o traz de volta.
cut-replaces = Dois modelos substituem um. “Desfazer” o traz de volta.
cut-cut = Cortar
cut-split = Dividir
# The Cut tool's button in the Parts mode, cutting the model into all its parts at once.
cut-parts-cut-all =
    { $count ->
        [one] Cortar em { $count } parte
       *[other] Cortar em { $count } partes
    }
cut-parts-unpainted = O modelo ainda está sendo pintado em partes.
cut-parts-no-cuts = Não há corte a fazer: nenhuma parte faz fronteira com outra.
cut-parts-settling = As linhas de corte ainda estão sendo atualizadas.
cut-parts-paint = Pintar em partes

## cut.rs

cut-nothing-selected = nada selecionado para cortar
cut-misses = o plano não atinge { $name }, então não há nada para cortar
cut-through-in-line = os três pontos estão em linha reta, então não definem um plano; clique neles novamente
cut-undrilled = os furos em { $name } não podem ser cortados exatamente, então suas metades os perderiam
cut-parts-paint-cancelled = Pintura cancelada
cut-lower-name = { $name } (inferior)
cut-upper-name = { $name } (superior)
cut-part-name = { $name } (parte { $index })
cut-dowel-name = { $name } (pino de encaixe { $index })
cut-no-room-for-joint = A face de corte não tem espaço para um encaixe.
# A verdict under the joint's sizes, before the cut is made and in the notice after it.
cut-fit-some = { $placed } de { $asked } fixações cabem.
# A changed size, by the name of its row: "Height: 1.50 mm instead of 2.00 mm".
cut-fit-smaller = { $size }: { $built } em vez de { $asked }
cut-fit-thin-wall = Restam apenas { $wall } de parede ao redor do encaixe.
cut-fit-most = { $size }: até { $value } cabe
cut-fit-most-together = { $size }: até { $value } cabe se o outro tamanho também for reduzido
cut-fit-not-relief = as metades não podem ser separadas em uma única direção
cut-fit-not-flat = um rabo de andorinha precisa de um corte plano
cut-fit-blocked = as metades não podem ser empurradas uma contra a outra na direção do encaixe: o modelo está no caminho
cut-fit-no-tip = o cone termina em ponta: neste ângulo e diâmetro, ele pode ter no máximo { $most } de altura
cut-fit-no-grip = a cavidade não seguraria a esfera: com esta folga, ela precisa conter pelo menos { $least }% dela
cut-joint-failed = O encaixe não pôde ser construído nas metades, que ficam simples: { $reason }
# Each starts with a space: it follows the cut's position directly.
cut-with-pins =
    { $count ->
        [one] Um pino fica na metade inferior.
       *[other] { $count } pinos ficam na metade inferior.
    }
cut-with-dowels =
    { $count ->
        [one] As duas metades têm um alojamento para um pino de encaixe, impresso ao lado delas.
       *[other] As duas metades têm alojamentos para { $count } pinos de encaixe, impressos ao lado delas.
    }
cut-with-magnets =
    { $count ->
        [one] Cada metade tem um alojamento para um ímã.
       *[other] Cada metade tem alojamentos para { $count } ímãs.
    }
cut-with-key =
    { $count ->
        [one] Uma chaveta percorre a face de corte.
       *[other] Uma chaveta percorre { $count } peças da face de corte.
    }
cut-with-cones =
    { $count ->
        [one] Um cone une as metades.
       *[other] { $count } cones unem as metades.
    }
cut-with-rods =
    { $count ->
        [one] As duas metades têm um furo para uma vareta metálica.
       *[other] As duas metades têm furos para { $count } varetas metálicas.
    }
cut-with-dovetail =
    { $count ->
        [one] Um rabo de andorinha une as metades.
       *[other] Um rabo de andorinha une { $count } peças da face de corte.
    }
cut-with-balls =
    { $count ->
        [one] Uma articulação esférica segura as metades.
       *[other] { $count } articulações esféricas seguram as metades.
    }
cut-bare =
    { $count ->
        [one] Uma peça da face de corte não tinha espaço para uma fixação.
       *[other] { $count } peças da face de corte não tinham espaço para uma fixação.
    }
cut-done = { $name } cortado em { $axis } { $position } mm
cut-done-tilted = { $name } cortado transversalmente a { $axis }, inclinado { $degrees }°
cut-done-open =
    { $open ->
        [one] { $name } cortado; um contorno de corte estava aberto e ficou sem fechamento
       *[other] { $name } cortado; { $open } contornos de corte estavam abertos e ficaram sem fechamento
    }
cut-nothing-to-split = nada selecionado para dividir
cut-line-unfinished = Desenhe uma linha no modelo primeiro: dois pontos, ou três para fechá-la.
cut-line-misses = a linha não deixa nada de { $name } de um lado, então não há nada para cortar
cut-line-not-solid = { $name } não é um sólido fechado, o que um corte ao longo de uma linha exige; repare-o primeiro
cut-line-done = { $name } cortado ao longo da linha
cut-line-too-few =
    { $count ->
        [one] a linha precisa de pelo menos { $count } ponto afastado dos outros
       *[other] a linha precisa de pelo menos { $count } pontos afastados uns dos outros
    }
cut-line-crosses = a linha cruza a si mesma; coloque um ponto em outro lugar
cut-line-flat = o contorno não envolve nenhuma área para cortar
cut-line-no-direction = a vista em que a linha foi desenhada não tem direção
cut-one-piece = { $name } é uma peça só
cut-split-done = { $name } dividido em { $count } partes
cut-cleaned = { $name } limpo, e é uma peça só
cut-split-joined =
    { $count ->
        [one] Um fragmento foi unido à parte que toca.
       *[other] { $count } fragmentos foram unidos às partes que tocam.
    }
cut-split-dropped =
    { $count ->
        [one] Um fragmento solto foi descartado.
       *[other] { $count } fragmentos soltos foram descartados.
    }
cut-split-failed = não foi possível dividir o modelo: { $reason }
cut-parted-off = Parte marcada cortada de { $name } onde se une ao resto
cut-no-neck = não há uma união estreita para cortar a partir do ponto marcado
cut-mended =
    { $count ->
        [one] Uma peça foi reparada para fechá-la.
       *[other] { $count } peças foram reparadas para fechá-las.
    }
cut-parts-done =
    { $count ->
        [one] { $name } cortado em { $count } parte
       *[other] { $name } cortado em { $count } partes
    }
cut-parts-one = nenhum corte retirou uma parte de { $name }; ele fica inteiro
cut-parts-failed-which =
    { $count ->
        [one] O corte { $cuts } não retirou nada; suas partes continuam juntas.
       *[other] Os cortes { $cuts } não retiraram nada; suas partes continuam juntas.
    }
cut-parts-unjoined =
    { $count ->
        [one] Um corte ficou sem seu encaixe.
       *[other] { $count } cortes ficaram sem seus encaixes.
    }
cut-parts-short =
    { $count ->
        [one] Um corte tem menos fixações ou fixações menores que o definido.
       *[other] { $count } cortes têm menos fixações ou fixações menores que o definido.
    }

## panels/inspector/cut.rs

cut-keep-both = Manter ambas
cut-keep-lower = Inferior
cut-keep-upper = Superior
# The two sides of a cut along a line: the side the line cuts off, and the model left.
cut-keep-part = Parte
cut-keep-rest = Restante
cut-mode-plane = Plano
cut-mode-line = Linha
cut-mode-parts = Partes
cut-line = Linha

## panels/inspector/cut/line.rs

cut-line-empty = Pressione no modelo para colocar o primeiro ponto.
cut-line-points = Pontos
cut-line-shape = Forma
cut-line-open = Aberta
cut-line-closed = Fechada
cut-line-knife-note = Uma linha aberta corta como uma faca: direto através do modelo, ao longo da vista em que foi desenhada. Feche-a para cortar ao redor de uma parte.
cut-line-take-back = Remover o último ponto
cut-line-clear = Limpar a linha
cut-snap-corner = Canto
cut-snap-edge = Aresta
cut-snap-free = Livre
cut-snap-note = Para onde um ponto vai: o canto ou a aresta mais próximos onde a superfície muda de direção, ou exatamente onde você o colocar.
# A closed line either cuts across a surface spanned over it, or straight through the model.
cut-line-film = Pela superfície
cut-line-through = Através do modelo
cut-line-film-note = O corte percorre uma superfície estendida sobre o contorno e retira apenas o que o contorno envolve.
cut-line-through-note = O contorno é pressionado direto através de todo o modelo, ao longo da vista em que foi desenhado.

## panels/inspector/cut/parts.rs

# The three steps of the Parts mode: painting the parts, going over the cuts between them, joining them.
cut-parts-step-parts = Partes
cut-parts-step-cuts = Cortes
cut-parts-step-joints = Encaixes
cut-parts-reading = Pintando o modelo em partes…
cut-parts-precision = Precisão
# The three counts of parts the model's own shape offers, fewest first.
cut-parts-precision-low = Baixa
cut-parts-precision-middle = Média
cut-parts-precision-high = Alta
cut-parts-precision-note = Em quantas partes o modelo é pintado, de três quantidades que sua forma oferece: baixa gera poucas partes grandes, alta muitas pequenas. Alterar isso desfaz a junção e a pintura manual das partes.
cut-parts-count = Partes
cut-parts-part = Parte { $index }
cut-parts-size = { $x } × { $y } × { $z } mm
cut-parts-too-big =
    { $count ->
        [one] Uma parte não cabe na impressora
       *[other] { $count } partes não cabem na impressora
    }
cut-parts-too-big-which =
    { $count ->
        [one] Parte { $parts }
       *[other] Partes { $parts }
    }
cut-parts-merge = Juntar as partes selecionadas
cut-parts-brush = Pintar manualmente
cut-parts-brush-note = Um traço pinta com a parte selecionada na lista, ou com a parte em que começa. Com Alt, ele passa as faces dessa parte às partes vizinhas.
cut-parts-brush-note-touch = Um traço pinta com a parte selecionada na lista, ou com a parte em que começa. Ative “Passar” acima do modelo, e um traço passa as faces dessa parte às partes vizinhas.
cut-parts-plain = Outras formas de dividir
cut-parts-finding = Procurando os cortes…
cut-parts-cuts = Cortes
cut-parts-cut = Corte { $index }
# Which two parts a cut runs between, as part numbers.
cut-parts-between = { $part } · { $other }
# A cut the user drew on the model, not one found between two parts.
cut-parts-drawn = Desenhado
cut-parts-remove-cut = Remover o corte e juntar suas partes
cut-parts-draw = Desenhar um corte
cut-parts-cuts-note = Cada corte percorre onde duas partes se encontram. Clique em um para ir até ele e arraste seus pontos sobre o modelo. Um corte desenhado retira o que seu contorno envolve.
cut-parts-joints = Encaixes
cut-parts-joints-all = Todos os cortes
cut-parts-joints-chosen = Corte selecionado
cut-parts-joints-note = Cada corte usa os encaixes definidos para todos, a menos que o corte selecionado receba os seus próprios.
cut-parts-joints-reading = Procurando onde os encaixes vão…
cut-parts-joints-joined = Cortes unidos
# The value beside "Cuts joined".
cut-parts-joints-joined-of = { $joined } de { $cuts }
cut-parts-joints-plain =
    { $count ->
        [one] { $count } corte não recebe encaixe
       *[other] { $count } cortes não recebem encaixe
    }
# Clicked, the notice selects the next such cut, brings the camera round to it and shows why.
cut-parts-joints-plain-go = Clique para ir ao próximo deles e ver o motivo.

## workspace.rs

tool-select = Seleção
tool-measure = Medição
tool-repair = Reparo
tool-hollow = Oco
tool-drain = Drenagem
tool-cut = Corte
tool-relief = Relevo
tool-supports = Suportes
tool-paint = Pintura
tool-shape = Forma
tool-check = Verificação
tool-print-settings = Parâmetros de impressão

## shortcuts.rs

action-undo = Desfazer
action-redo = Refazer
action-select-all = Selecionar tudo
action-deselect = Desmarcar a seleção
action-duplicate = Duplicar
action-remove = Remover da plataforma
action-toggle-shown = Ocultar ou mostrar os modelos selecionados
action-show-all = Mostrar todos os modelos da plataforma
action-close-line = Fechar a linha
action-next-view = Próxima vista
action-previous-view = Vista anterior
action-frame-view = Enquadrar a vista
# Draws every plate of the project in a row beside the one being edited, or only that one.
action-all-plates = Todas as plataformas lado a lado
action-interface-larger = Interface maior
action-interface-smaller = Interface menor
action-interface-actual = Interface no tamanho do sistema
action-settings = Configurações
action-sheet = Esta folha
action-find = Localizar
action-layer-on = Avançar uma camada
action-layer-back = Voltar uma camada
action-ten-layers-on = Avançar dez camadas
action-ten-layers-back = Voltar dez camadas
action-play = Reproduzir
action-new-plate = Nova plataforma
action-new-project = Novo projeto
action-open-project = Abrir um projeto
action-save-project = Salvar o projeto
action-save-project-as = Salvar o projeto como
action-import-model = Importar um modelo
action-slice = Fatiar
shortcut-group-tools = Ferramentas
shortcut-group-plate = A plataforma
shortcut-group-window = A janela
shortcut-group-layers = As camadas
shortcut-group-files = Arquivos
shortcut-group-view = A vista
shortcut-group-pointer = Mouse e trackpad
gesture-move-focus = Passar de um controle a outro
gesture-move-focus-keys = Tab, Shift + Tab
gesture-press-focus = Pressionar o controle em foco
gesture-press-focus-keys = Enter ou Espaço
gesture-leave-focus = Sair do controle em foco
gesture-leave-focus-keys = Esc
gesture-add-selection = Adicionar à seleção
gesture-add-selection-keys = Cmd + clique
gesture-pick-between = Selecionar um intervalo na lista
gesture-pick-between-keys = Shift + clique
gesture-orbit = Orbitar
gesture-orbit-keys = Arrastar
gesture-pan = Deslocar
gesture-pan-keys = Arrastar com o botão direito
gesture-zoom = Zoom
gesture-zoom-keys = Rolar
gesture-zoom-mask = Zoom na máscara
gesture-zoom-mask-keys = Rolar ou pinçar
gesture-move-mask = Mover a máscara
gesture-move-mask-keys = Arrastar
gesture-whole-mask = Mostrar a máscara inteira
gesture-whole-mask-keys = Clique duplo
status-removed-models =
    { $count ->
        [one] Removido { $count } modelo
       *[other] Removidos { $count } modelos
    }

## panels/shortcuts_sheet.rs

shortcuts-title = Atalhos de teclado
shortcuts-find = Localizar uma tecla
shortcuts-all = Todas as teclas
shortcuts-list-keyboard = Teclado
shortcuts-list-pointer = Ponteiro
shortcuts-changed =
    { $count ->
        [one] { $count } alterado
       *[other] { $count } alterados
    }
shortcuts-none-found = Nenhuma tecla com esse nome
shortcuts-taken = { $keys } já faz { $action }
shortcuts-taken-why = “Substituir” tira essa combinação de { $action }, que mantém as outras teclas.
shortcuts-replace = Substituir
shortcuts-keep = Cancelar
shortcuts-reset-all = Redefinir todas as teclas
shortcuts-reset-all-asked = Redefinir todas as teclas?
shortcuts-reset-all-tooltip = Cada ação volta às teclas com que veio
shortcuts-stop = Parar sem manter

## ui/widgets/binding.rs

binding-change = Pressionar para gravar outra tecla
binding-listening = Pressione as teclas
binding-done = Concluir
binding-stop = Parar sem manter
binding-add = Adicionar uma tecla
binding-clear = Tirar esta tecla
binding-reset = Voltar às teclas com que veio

## settings.rs

settings-page-supports = Suportes
settings-page-hollow = Oco
settings-page-drain = Drenagem
settings-page-recipes = Receitas
settings-page-general = Geral
settings-page-updates = Atualizações
settings-tab-resins = Resinas
settings-tab-machine = Impressora
settings-tab-network = Rede
settings-new-resin = Nova resina
settings-new-printer = Nova impressora
settings-new-profile = Novo perfil
settings-new-recipe = Nova receita
settings-copy-name = { $name } cópia

## supports.rs

supports-placing-place = Colocar
supports-placing-fill = Preencher
supports-placing-block = Bloquear
supports-placing-erase = Apagar
supports-nothing-visible = Nada visível na plataforma para sustentar.
supports-pick-a-model = Selecione um modelo para gerar os suportes dele. Clique com Cmd para adicionar outro modelo.
supports-pick-a-model-touch = Selecione um modelo para gerar os suportes dele.
# Beside the cursor while a carried support is refused: what stops it standing there.
supports-refused-collides = Toca o modelo
supports-refused-leans = Inclina demais
supports-refused-no-footing = Sem lugar para a base ficar
supports-refused-no-hold = Sem superfície para a ponta segurar
supports-refused-too-long = Longo demais para um pilar pequeno
supports-nothing-visible-error = nada visível na plataforma para sustentar
supports-placed =
    { $count ->
        [0] Nada na plataforma precisa de sustentação
        [one] Colocado { $count } suporte
       *[other] Colocados { $count } suportes
    }
supports-cancelled = Colocação cancelada
supports-placed-sized =
    { $count ->
        [one] Colocado 1 suporte: { $light } leve, { $medium } médio, { $heavy } pesado e { $steady } de estabilização
       *[other] Colocados { $count } suportes: { $light } leves, { $medium } médios, { $heavy } pesados e { $steady } de estabilização
    }
supports-auto-no-shape = { $name } usa o perfil de suporte { $id }, que não está no catálogo
supports-no-automatic = O catálogo não tem perfil de suporte automático
supports-no-profile = O catálogo não tem o perfil de suporte { $id }
supports-group-name = Grupo { $index }
supports-cannot-grow = Não foi possível gerar os suportes: { $reason }
supports-growth-stopped = A geração dos suportes parou sem resposta
surfaces-cannot-build = Não foi possível preparar a superfície onde os suportes ficam: { $reason }
surfaces-build-stopped = A preparação da superfície onde os suportes ficam parou sem resposta

## panels/title_bar/agents.rs

# The agents' ring, as a screen reader names it.
agents-title = Agentes
# A group of the list, one an agent: its chat client's name, then what it does now.
agents-working = { $client } · trabalhando
agents-idle = { $client } · aguardando
# A second agent of the same chat client, numbered.
agents-numbered = { $client } { $number }
# The name of an agent whose chat client gave none.
agents-unnamed = Agente
# Under an agent while it opens a model as a new job, before the job has a revision.
agents-opening = Abrindo um modelo…
# Under a model's name in the list: its latest revision and what the check found in it.
agents-revision-clean = Revisão { $revision } · nenhum problema encontrado
agents-revision-problems = Revisão { $revision } · problemas encontrados
agents-revision = Revisão { $revision }
agents-revision-project = Revisão { $revision } · projeto
# Under a model's name while its agent works on it: what the agent does now.
agents-starting = Revisão { $revision } · iniciando
agents-checking = Revisão { $revision } · verificando
agents-drawing = Revisão { $revision } · fazendo imagens
agents-writing = Revisão { $revision } · gravando o arquivo
agents-sending = Revisão { $revision } · enviando para a impressora
agents-reading-print = Revisão { $revision } · olhando uma impressão
agents-changing = Revisão { $revision } · alterando o modelo
agents-show-tooltip = Mostrar esta revisão na plataforma
agents-open-project-tooltip = Abrir este projeto
agents-hide-tooltip = Ocultar da lista até o agente pegar outro modelo
agents-delete-tooltip = Excluir esta tarefa e suas revisões do disco
# The delete button while the agent runs a tool on this job.
agents-delete-busy-tooltip = O agente está trabalhando nesta tarefa
# The agents' ring on hover, a line an agent at work: its group name, the model, what it does, and for how long.
agents-ring-line = { $agent }: { $model }, { $detail }, { $time }
# The same while the agent works on no model yet.
agents-ring-busy = { $agent }, { $time }
# A row under the agents when one's chat client extension is of another version than this window.
agents-extension-update = Atualizar a extensão do cliente de chat
agents-extension-version = Extensão { $extension } · janela { $window }
agents-extension-update-tooltip = Baixar e abrir a extensão da versão desta janela
agents-follow = Acompanhar agentes
agents-follow-tooltip = Executar na plataforma, de imediato, cada revisão que um agente salvar

## link.rs

# A chat client prepares a model over MCP; each change it keeps is a numbered revision of its job, shown again on the plate.
link-replaying = Mostrando a revisão { $revision } da tarefa { $job } do cliente de chat
# The name of the plate an agent's job stands on, when the model's name is a plate's already.
link-plate-numbered = { $model } { $number }
# A revision the user asked to see from the agents' list that was made by edits on the plate shown, so it is there already.
link-revision-on-plate = a revisão { $revision } da tarefa { $job } foi feita nesta plataforma e já está nela
link-revision-unreadable = não foi possível ler a revisão { $revision } da tarefa { $job }
# The agents' list named a job whose folder name is not a job's.
link-no-job = não há tarefa chamada { $job }
# The system stopped the window from reading a revision's plate off the drawing thread.
link-plate-unread = não foi possível ler a plataforma da revisão

## measure.rs

measure-snapped-corner = em um canto
measure-snapped-edge = em uma aresta
measure-snapped-free = livre

## panels/inspector/supports.rs

supports-grow-inside = Sustentar a cavidade
supports-grow-inside-tooltip = Retira os suportes dentro das cavidades de modelos ocos e os gera de novo pelo perfil acima. “Gerar os suportes” sustenta um modelo só por fora.
supports-remove-inside = Excluir os suportes da cavidade
supports-remove-inside-tooltip =
    { $count ->
        [one] Retira o { $count } suporte dentro das cavidades de modelos ocos, incluindo um editado à mão.
       *[other] Retira os { $count } suportes dentro das cavidades de modelos ocos, incluindo os editados à mão.
    }
supports-removed-inside =
    { $count ->
        [one] Retirado { $count } suporte das cavidades
       *[other] Retirados { $count } suportes das cavidades
    }
supports-where = Onde
supports-clean-surface-about = Pinte as faces feitas para serem vistas. Uma execução automática deixa o espaçamento dos contatos maior ali e usa as pontas mais leves.
supports-picked = Selecionados
supports-picked-help = “Gerar de novo” devolve os suportes selecionados à execução automática, e a próxima geração os constrói do zero. “Para o grupo” os constrói pelo perfil do grupo em uso. “Unir em um” junta suportes de um modelo em uma única árvore em um tronco.
supports-stat-parts = Partes
supports-stat-supports = Suportes
supports-move-to-group = Para o grupo
supports-grow-these-again = Gerar de novo
supports-merge-these = Unir em um
supports-merge-refused-collides = Estes suportes não podem ser unidos: o modelo está no caminho.
supports-merge-refused-leans = Estes suportes não podem ser unidos: uma escora inclinaria demais.
supports-merge-refused-no-footing = Estes suportes não podem ser unidos: o tronco não tem onde ficar.
supports-merge-refused-no-hold = Estes suportes não podem ser unidos: uma ponta não tem superfície para segurar.
supports-merge-refused-too-long = Estes suportes não podem ser unidos: um pilar pequeno ficaria longo demais.
supports-remove-these = Remover estes suportes
supports-grow-again = Gerá-los de novo
supports-grow = Gerar os suportes
supports-grow-tooltip = Corta { $scope } para encontrar o que fica suspenso sobre nada.
supports-placing = Colocando suportes
supports-sizes = Tamanhos
support-sizes-help = Um suporte é construído mais pesado onde sustenta mais. A parcela de um suporte é o volume de modelo acima da ponta dele sob uma ilha ou um balanço, dividido entre ele e todos os suportes acima dele; um degrau é dimensionado pela resina que ele projeta em uma camada. Cada valor é o mínimo a partir do qual um suporte é construído nessa forma.
support-islands-help = Pontas sob uma ilha pequena ficam mais próximas entre si do que o espaçamento dos contatos. A partir da primeira área abaixo, elas ficam mais afastadas, e a partir da segunda, no espaçamento total.
support-island-wider = Espaçamento maior nas ilhas a partir de
support-island-full = Espaçamento total nas ilhas a partir de
supports-place = Colocar
support-size-share = Parcela para { $shape }
support-size-step = Degrau para { $shape }
support-group-steps = Degraus
support-group-steadying = Estabilização
support-steps-help = Um degrau é uma prateleira projetada em uma camada, dimensionada pela resina que projeta. As faces que sobem da aresta de um degrau são sustentadas como parte dele até o alcance dele, onde se inclinam da vertical além da inclinação perto de um degrau.
support-step-height = Alcance para { $shape }
support-step-lean = Inclinação perto de um degrau
support-steadying-help = Uma parte que sobe em faces suaves demais para ceder é estabilizada por alguns suportes finos, para o descolamento não balançá-la. Inclinação é quanto uma face se afasta da vertical antes de ser estabilizada, espaçamento é a distância entre esses suportes, e a área inclinada mínima é o tamanho que uma face precisa ter para receber algum.
support-steady-lean = Inclinação
support-steady-spacing = Espaçamento
support-steady-area = Área inclinada mínima
supports-remove-picked-tooltip = Remover os suportes dos modelos selecionados
supports-on-picked = Nos modelos selecionados
supports-profiles = Perfis
supports-edit-profiles = Editar os perfis
supports-mode-pick = Selecionar suportes
supports-mode-place = Colocar suportes
supports-mode-area = Pintar ou bloquear uma área
supports-mode-shape = Forma dos suportes
supports-lost-head-blocked =
    { $count ->
        [one] { $count } suporte não tem espaço para a ponta
       *[other] { $count } suportes não têm espaço para as pontas
    }
supports-lost-faces-up =
    { $count ->
        [one] { $count } suporte está em uma face voltada para cima
       *[other] { $count } suportes estão em faces voltadas para cima
    }
supports-lost-no-ground =
    { $count ->
        [one] { $count } suporte não tem onde ficar
       *[other] { $count } suportes não têm onde ficar
    }
supports-under-clearance =
    { $count ->
        [one] { $count } suporte fica mais perto do modelo do que a folga dele
       *[other] { $count } suportes ficam mais perto do modelo do que a folga deles
    }
supports-drop-preset =
    { $count ->
        [one] Remover { $name } e seu { $count } suporte
       *[other] Remover { $name } e seus { $count } suportes
    }
supports-clear-preset =
    { $count ->
        [one] Remover seu { $count } suporte
       *[other] Remover seus { $count } suportes
    }
bin-click-again = Pressionar de novo para remover

## panels/settings.rs

settings-title = Configurações
settings-group-profiles = Perfis das ferramentas
settings-group-window = Aplicativo
settings-shortcuts = Atalhos de teclado
settings-import = Importar
settings-cannot-export = não foi possível exportar o perfil
settings-cannot-delete = não foi possível excluir o perfil
settings-cannot-reset = não foi possível redefinir os perfis que não puderam ser lidos
settings-name = Nome

## panels/settings/machines.rs

machines-title = Impressora e resina
machines-search = Suas impressoras
machines-no-match = Nenhuma impressora com esse nome.
machines-from-library = Selecione a sua na biblioteca
machines-add = Adicionar uma impressora
machines-from-file = De um arquivo de perfil de impressora, ou solte um aqui
machines-import = Importar uma impressora
machines-remove = Remover esta impressora
machines-import-file = Importar uma impressora de um arquivo
machines-pick = Selecione uma impressora, ou adicione uma da biblioteca.
machines-in-hand = A plataforma imprime nesta
machines-maker-format = { $maker } · .{ $format }
machines-use = Usar esta impressora
machines-cannot-add-printer = não foi possível adicionar uma impressora
machines-cannot-add-machine = não foi possível adicionar a impressora
machines-cannot-add-a-resin = não foi possível adicionar uma resina
machines-cannot-add-resin = não foi possível adicionar a resina
machines-cannot-duplicate-resin = não foi possível duplicar a resina
machines-cannot-remove = não foi possível remover a impressora
machines-cannot-take-resin-off = não foi possível tirar a resina
machines-cannot-delete-resin = não foi possível excluir a resina

## panels/inspector/check.rs

check-filter-islands = Ilhas
check-support-islands = Sustentar
check-previous = Problema anterior
check-next = Próximo problema
check-stood =
    { $count ->
        [0] Nenhuma ilha tinha uma parte inferior onde colocar um suporte
        [one] Colocado { $count } suporte em { $group }
       *[other] Colocados { $count } suportes em { $group }
    }
check-fact-checking = verificando
check-fact-none = nenhum problema
check-fact-issues =
    { $count ->
        [one] { $count } problema
       *[other] { $count } problemas
    }
check-reading = Lendo cada camada da pilha…
# Shown under the issues a quick background check found, while the full check runs.
check-quick-found = Encontrado por uma verificação rápida. Lendo cada pixel…
check-reads-layers = A verificação lê as camadas, que são cortadas assim que há um modelo na plataforma e uma impressora para cortá-lo.
check-measuring = medindo
check-hardest-pull = Maior tração
check-disc = Puxa como um disco de
check-widest-step = Maior degrau
check-grows-by = Cresce em
check-layer = Camada { $layer }
check-layer-lower = camada { $layer }
check-peel = Descolamento
check-nothing-found = Nada encontrado que possa falhar
check-nothing-found-why = Sem ilhas, sem pescoço puxado além do limite e sem camada puxando o filme com força demais.
check-issues-help = Ilhas começam no ar e ficam presas ao filme. Alavancas são pescoços finos que uma tração para o lado pode quebrar, ventosas são ocos fechados que a elevação suga, e seções finas podem nem se formar. Clique em uma linha para ir à camada dela.
check-peel-help = Cada elevação arranca a camada nova do filme, e uma camada mais larga puxa com mais força. A maior tração é a pior camada, mostrada como o disco que puxaria igual; o maior degrau é onde a área cresce mais de uma camada para a próxima. Inclinar ou tornar o modelo oco reduz os dois.
check-put-islands-back = Recolocar as ilhas
check-remove-islands = Remover
check-remove-islands-note = Apaga as ilhas do arquivo gravado e verifica de novo. Só as ilhas saem; o que estava sobre elas fica e é listado para ser sustentado.
check-hanging-passes =
    { $count ->
        [one] E mais { $count } camada do que estava sobre elas.
       *[other] E mais { $count } camadas do que estava sobre elas.
    }
check-remove-next =
    { $count ->
        [one] Remover a próxima { $count } ilha
       *[other] Remover as próximas { $count } ilhas
    }
check-remove-next-note = Tira mais uma camada de cada parte deixada suspensa, aquela em que ela começa, e verifica de novo.
check-no-islands-to-take = Nenhuma ilha para tirar
check-erased-note = Apagado do arquivo; qualquer coisa deixada suspensa é listada abaixo.
check-more-layers = e mais { $count } camadas
check-section-cups = Ventosas
check-section-levers = Pescoços fracos
check-drill-cups = Furar
check-support-levers = Sustentar
check-auto-orient = Orientar automaticamente
check-least-peel = Reduzir o descolamento
check-lift-settings = Configurações de elevação
check-place = Mover para espaço livre
check-fit-volume = Escalar para caber
check-combine = Combinar
check-drill-drains = Fazer furos de drenagem
check-cups-vent-help = “Furar” faz um furo de ventilação pela parede mais fina no fundo de cada ventosa, para o ar entrar e a ventosa soltar. Uma ventosa que fica na plataforma ou cujas paredes são grossas demais fica para você: eleve o modelo sobre suportes ou gire-o. “Orientar automaticamente” procura uma posição sem ventosas.
check-necks-held-help = “Sustentar” coloca suportes sob a parte que cada pescoço fraco carrega, quantos forem necessários para o pescoço suportar a carga. “Orientar automaticamente” procura uma posição que coloque menos carga nos pescoços.
check-stood-levers =
    { $count ->
        [0] Nenhum pescoço fraco tinha uma parte inferior onde colocar um suporte
        [one] Colocado { $count } suporte em { $group }
       *[other] Colocados { $count } suportes em { $group }
    }
check-vented-cups =
    { $count ->
        [0] Nenhuma ventosa tinha uma parede fina o bastante para furar
        [one] { $count } furo de ventilação feito em uma ventosa
       *[other] { $count } furos de ventilação feitos em ventosas
    }
check-cups-on-the-plate =
    { $count ->
        [one] { $count } ventosa fica na plataforma: eleve o modelo sobre suportes ou gire-o
       *[other] { $count } ventosas ficam na plataforma: eleve os modelos sobre suportes ou gire-os
    }
# Set after a fix's result: how many issues it could not fix.
check-left-to-you = { $count } restantes para corrigir à mão
# A section of Check's panel: what reading the layers of the stack found.
check-layers = Nas camadas
# A card of Check: models past the plate, in its inset, or meeting another.
check-card-way = Posicionamento
# A card of Check: models that hold resin they should not.
check-card-resin = Oco e drenagem
# A card of Check: models whose supports were made while their plate printed another resin.
check-card-other-resin = Suportes para outra resina
check-card-thin = Seções finas
# Beside a kind of issue that has no automatic fix.
check-card-by-hand = à mão
# Beside a kind of issue found on several layers.
check-card-layers = camadas { $first }–{ $last }
check-thin-no-fix = Sem correção automática: engrosse estas seções no modelo.
check-fact-fixing = corrigindo
check-undo-fix = Desfazer esta correção
check-fix-all = Corrigir tudo
check-fix-issues-tip = Move modelos que estão no caminho, faz furos de drenagem e furos de ventilação nas ventosas e depois coloca suportes, nessa ordem. Um único desfazer reverte tudo.
check-place-tip = Move só os modelos que estão no caminho, cada um para o lugar livre mais próximo, e gira um modelo que não caiba de outro jeito. Quando não há mais espaço, organiza a plataforma inteira de novo.
check-fit-volume-tip = Reduz um modelo grande demais para a área de impressão até ele caber.
check-combine-tip = Abre “Relevo” com os dois modelos que se tocam, para uni-los em um.
check-drill-drains-tip = Encontra furos de drenagem que deixam cada modelo selado esvaziar.
check-support-islands-tip = Coloca um suporte sob cada ilha, em um grupo separado.
check-put-islands-back-tip = Recoloca as ilhas removidas no arquivo.
check-least-peel-tip = Gira os modelos para a posição com a menor força de descolamento no filme.
check-lift-settings-tip = Abre as configurações de elevação.
check-plate = Na plataforma
check-plate-help = Encontrado assim que os modelos param, antes de qualquer camada ser lida. Clique em uma linha para ir até ele.
# Beside a model's name, where it, its supports or its raft stand.
check-row-past = fora da área de impressão
# Beside a model's name, where it, its supports or its raft stand.
check-row-inset = na margem da plataforma
# The other model's name.
check-row-meets = encosta em { $name }
# Beside the name of a hollowed model none of whose holes drains its cavity.
check-row-sealed = oco sem furo de drenagem
# Beside the name of a solid model that hollowing would save much resin on.
check-row-solid = vale tornar oco
# Beside a model's name: its supports were made while it stood on a plate printing this resin.
check-row-other-resin = suportes feitos para { $resin }
check-row-hanging = fica suspenso sobre nada · { $area } mm²
check-row-islands =
    { $count ->
        [one] { $area } mm²
       *[other] { $count } ilhas · { $area } mm²
    }
check-row-lever = { $lever } mm · { $stress } MPa
check-row-levers = { $count } alavancas · { $stress } MPa
check-row-cup = { $area } mm²
check-row-cups = { $count } ventosas · { $area } mm²
check-row-thin =
    { $count ->
        [one] { $width } mm
       *[other] { $count } finas · { $width } mm
    }
check-row-peel = { $force } N
check-issue-island = Ilha
check-issue-hanging = Parte deixada suspensa
check-issue-lever = Pescoço fraco
check-issue-peel = Descolamento difícil
check-issue-cup = Ventosa
check-issue-thin = Seção fina
check-removed =
    { $count ->
        [one] { $count } ilha tirada do arquivo
       *[other] { $count } ilhas tiradas do arquivo
    }

## panels/prepare_row.rs

prepare-row-tooltip = Prepara { $scope } para a impressão.
prepare-row-recipe = A receita que “Preparar para impressão” usa
# Over the held run square while a run waits; Continue and End are in its notice.
prepare-row-waiting = “Preparar para impressão” aguarda: continue ou encerre no aviso.
# Group names in the list of recipes.
prepare-row-built-in = Integradas
prepare-row-yours = Suas
prepare-row-edit-recipes = Editar receitas

## panels/plate_summary.rs

summary-layer = Camada
summary-layer-range = { $fewest } a { $most }
summary-layers = Camadas
summary-vertices = Vértices
summary-triangles = Triângulos
summary-price = Preço
summary-exposure = Exposição
summary-cured-area = Área curada
summary-volume = Volume
summary-weight = Peso
summary-time = Tempo
summary-resin = Resina
summary-time-to-layer = Tempo até aqui
summary-details = Detalhes
summary-model = Modelo
summary-supports = Suportes
summary-broken =
    { $count ->
        [one] { $count } modelo está danificado
       *[other] { $count } modelos estão danificados
    }
summary-broken-why =
    { $count ->
        [one] O que for fatiado dele pode não imprimir.
       *[other] O que for fatiado deles pode não imprimir.
    }

## ui/widgets.rs

duration-hours = { $hours }h{ $minutes }m{ $seconds }s
duration-minutes = { $minutes }m{ $seconds }s
ago-never = nunca
ago-just-now = agora mesmo
ago-minutes = há { $count } min
ago-hours = há { $count } h
ago-days =
    { $count ->
        [1] ontem
       *[other] há { $count } dias
    }
ago-weeks =
    { $count ->
        [1] na semana passada
       *[other] há { $count } semanas
    }

## ui/widgets/field.rs

field-back-to = Voltar para { $value } { $unit }
field-printer-address = Endereço da impressora

## ui/widgets/field/condition.rs

# The button beside a condition box that lists the names it can read.
condition-insert = Inserir um valor

## ui/widgets/layout.rs

dialog-close = Fechar  Esc
# The same tooltip where there is no Esc key.
dialog-close-touch = Fechar
# Tooltip of the arrow in the title row of the Settings, Machine and resin and Keyboard shortcuts windows on a phone: one step back, out of an open form or brand, or to the window's list.
dialog-back = Voltar

## ui/widgets/list.rs

list-hide = Ocultar na visualização
list-show = Mostrar na visualização

## ui/widgets/colour.rs

# Hover text of a colour swatch: what it colours, then its hex code.
colour-swatch = { $name } { $hex }
colour-opacity = Opacidade { $percent }%

## ui/widgets/touch_bar.rs

# One line of the list behind the touch bar's question mark. $gesture is `hint-tap` or `hint-drag`,
# $what one of the `hint-*` texts, a thing or a verb: "Tap: two points", "Drag: erase".
touch-gesture = { $gesture }: { $what }

## panels/inspector/measure.rs

measure-reading = Leitura
measure-caught = Ajuste
measure-clear = Limpar
measure-points = Pontos
measure-planes = Planos
measure-snap-to = Ajustar a
measure-snap-corner = Canto
measure-snap-edge = Aresta
measure-snap-free = Livre
measure-snap-corner-note = Um ponto vai para o canto mais próximo onde a superfície muda de direção.
measure-snap-edge-note = Um ponto vai para a aresta mais próxima onde a superfície muda de direção.
measure-snap-free-note = Um ponto fica exatamente onde é colocado.
measure-show-axes = Mostrar dX, dY, dZ na visualização
measure-along-surface = Medir pela superfície
# A reading's label: the length of the shortest way between the points over the model.
measure-on-surface = Pela superfície
measure-walk-finding = Procurando o caminho mais curto pela superfície…
measure-walk-apart = Os pontos não estão em um mesmo modelo, então nenhuma superfície os liga.
measure-walk-unreachable = Os pontos estão em cascas separadas do modelo, então nenhuma superfície os liga.
measure-walk-stopped = Cancelado antes de encontrar o caminho pela superfície.
measure-walk-failed = Nenhum caminho pela superfície foi encontrado: { $why }.
measure-second-point = Escolha o segundo ponto.
measure-two-points = Escolha dois pontos em um modelo.
measure-distance = Distância
measure-second-face = Escolha a segunda face plana.
measure-two-faces = Escolha duas faces planas em um modelo.
measure-gap = Vão
measure-angle = Ângulo
measure-between-centres = Entre os centros
measure-not-parallel = Não são paralelas, então não há um único vão entre elas.

## panels/inspector/hollow.rs

hollow-shell = Casca
hollow-infill = Preenchimento
hollow-keep-solid = Manter sólido
hollow-keep-thin = Manter partes finas sólidas
hollow-keep-thin-note = Onde o modelo é mais fino que isto, ele continua sólido, para que partes finas como dedos e lâminas não sejam tornadas ocas.
hollow-thinner-than = Mais fino que
hollow-keep-solid-clicks = Clique no modelo para manter a parede sólida ali, clique com Shift para prolongar uma haste a partir do último bloqueador, clique com Alt em um bloqueador para removê-lo.
hollow-keep-solid-clicks-touch = Toque no modelo para manter a parede sólida ali. Ative “Haste” acima do modelo e um toque prolonga uma haste a partir do último bloqueador; ative “Remover” e um toque em um bloqueador o remove.
hollow-drainage = Drenagem
hollow-looking = Procurando resina presa
hollow-drains = A resina consegue sair de todas as cavidades da plataforma.
hollow-trapped =
    { $count ->
        [one] Há resina presa em { $count } lugar
       *[other] Há resina presa em { $count } lugares
    }
hollow-trapped-note = Cada um precisa de um furo próprio. Ative o raio X para ver o espaço que ela ocupa.
hollow-drain-trapped = Drenar a resina presa
hollow-inside = Por dentro
hollow-outside = Por fora
hollow-inside-note = A parede cresce para dentro; o exterior não é alterado.
hollow-outside-note = A parede cresce para fora, fazendo um molde do modelo.
hollow-bottom-through = Fundo aberto
hollow-fact = Parede de { $value } mm
hollow-nothing-done = Nada tornado oco ainda
hollow-bottom-through-note = A parede cresce para dentro e o piso em que o modelo se apoia é cortado, então a cavidade drena sem furo. Na plataforma, ela continua selada até a impressão ser retirada, então adicione um pequeno furo de ventilação perto do topo.
hollow-shell-help = Um modelo oco usa menos resina e puxa menos o filme. A parede é a espessura que a casca mantém; cerca de 2 mm serve para a maioria das peças. Uma cavidade precisa de um furo de drenagem, senão a resina presa dentro pode rachar a peça depois.
hollow-wall = Parede
hollow-precision = Precisão
hollow-precision-note = A precisão é o quanto a cavidade sai suave, em uma grade de { $lattice } mm. Não é a altura da camada.
hollow-empty = A cavidade fica vazia.
hollow-hive = Colmeia
hollow-grid = Grade
hollow-scaffold = Treliça
hollow-cell = Célula
hollow-cell-hive = Diâmetro do hexágono
hollow-cell-grid = Largura da célula
hollow-density = Densidade
hollow-infill-walls-are = As paredes saem com { $mm } mm de espessura.
hollow-infill-struts-are = As barras saem com { $mm } mm de espessura.
hollow-infill-thin = O preenchimento sai com { $mm } mm de espessura, fino demais para imprimir: aumente as células ou a densidade.
hollow-walled-note = As células ficam sobre a plataforma, ligadas umas às outras por furos redondos fileira acima de fileira, para a resina correr de célula em célula em direção a um furo de drenagem.
hollow-scaffold-note = Barras nas arestas de um cubo apoiado em um canto: todas se inclinam, então nenhuma começa no ar, e a treliça também faz contraventamento lateral.
hollow-blocker-fit = Ajustar à espessura
hollow-blocker-fixed = Tamanho fixo
hollow-blocker-fit-note = Cada bloqueador preenche o modelo onde há um clique, com a espessura que o modelo tem ali.
hollow-blocker-reach = Além da parede
hollow-blocker-reach-note = Até onde cada bloqueador atravessa a parede para dentro da cavidade.
hollow-clear-blockers =
    { $count ->
        [one] Limpar { $count } bloqueador
       *[other] Limpar { $count } bloqueadores
    }
hollow-hollow = Tornar oco
hollow-hollowing = Tornando oco
hollow-hollowed = Tornado oco
hollow-resin-saved = Resina economizada
hollow-coarsened = Este modelo precisou de mais memória do que o limite permite, então a cavidade foi cortada em uma grade de { $lattice } mm.
hollow-stale = Os valores mudaram desde então. Torne oco novamente para atualizar.
hollow-make-solid = Tornar sólido novamente

## panels/inspector/print_settings.rs

print-bottom-layers = Camadas de base
print-exposure = Exposição
print-bottom-exposure = Exposição da base
print-light-off = Pausa sem luz
print-before-lift = Antes da elevação
print-after-lift = Depois da elevação
print-after-retract = Depois da retração
# Heading over the bottom layers' own rests, beneath every layer's.
print-bottom-rests = Camadas de base
print-lift = Elevação
print-lift-speed = Velocidade de elevação
print-retract-speed = Velocidade de retração
print-use-profiles = Usar as configurações dos perfis
print-exposure-help = Por quanto tempo a tela ilumina cada camada. Curto demais, partes finas falham ou as camadas se separam; longo demais, os detalhes incham e os furos se fecham. As camadas de base são iluminadas por mais tempo para a impressão grudar na plataforma, e as camadas de transição reduzem o tempo aos poucos de um para o outro.
print-waiting-help = Pausas que deixam a resina assentar. A pausa sem luz é uma espera antes de cada camada ser iluminada; os tempos de repouso esperam depois da exposição, no topo da elevação e quando a plataforma já voltou. Esperas mais longas ajudam resina espessa e camadas grandes, ao custo de tempo de impressão.
print-motion-help = Depois de cada camada, a plataforma se eleva para descolá-la do filme e depois volta para baixo. Uma elevação mais lenta descola com mais suavidade, o que camadas grandes ou frágeis precisam, e a elevação precisa ser alta o bastante para o filme soltar.
print-motion-waits = Movimento e esperas
print-motion = Movimento
print-carried = Transferido de { $exposure } s em { $from } µm para a camada de { $to } µm.
print-transition = Transição
print-transition-layers = Camadas de transição
print-transition-type = Tipo de transição
print-linear = Linear
print-step = Diferença entre camadas
print-resting = Repouso
print-no-light = A potência da luz é 0 nas camadas normais, então elas não curam.
print-no-light-bottom = A potência da luz é 0 nas camadas de base, então elas não curam.
print-no-lift = A plataforma nunca se eleva entre as camadas, então elas não descolam do filme.
print-no-lift-bottom = A plataforma nunca se eleva entre as camadas de base, então elas não descolam do filme.
# $lift and $retract carry their unit.
print-uneven = A plataforma se eleva { $lift } entre as camadas e volta { $retract }. Ela precisa voltar o mesmo tanto que se elevou.
print-uneven-bottom = A plataforma se eleva { $lift } entre as camadas de base e volta { $retract }. Ela precisa voltar o mesmo tanto que se elevou.
# The file keeps exposures in coarse steps; $format is its extension.
print-rounded = Um arquivo .{ $format } guarda a exposição em passos maiores: { $asked } s é gravado, e impresso, como { $stated } s.
print-rounded-bottom = Um arquivo .{ $format } guarda a exposição das camadas de base em passos maiores: { $asked } s é gravado, e impresso, como { $stated } s.

## panels/inspector/relief.rs

relief-tile-size = Tamanho do ladrilho
relief-angle = Ângulo
relief-depth = Profundidade
relief-precision = Precisão
relief-builtins = Texturas
relief-texture-leather = Couro
relief-texture-matte = Grão fosco
relief-texture-carbon = Trama de carbono
relief-texture-weave = Trama de cesto
relief-texture-honeycomb = Colmeia
relief-texture-hex-blocks = Blocos hexagonais
relief-texture-reptile = Réptil
relief-texture-ripples = Ondulações
relief-texture-wood = Madeira
relief-texture-bark = Casca de árvore
relief-texture-stone = Pedra
relief-texture-rock = Rocha
relief-invert = Inverter a imagem
relief-smoothing = Suavização
relief-symmetric = Simétrico em relação ao cinza médio
relief-hold = Deixar plano
relief-hold-bottom = Faces para baixo
relief-hold-top = Faces para cima
relief-hold-note = Faces a até esta quantidade de graus de estarem voltadas para a plataforma, ou de estarem voltadas direto para cima, mantêm a forma, e o relevo para na aresta delas. Zero não deixa nenhuma.
relief-paint = Onde
relief-paint-brush = Pintar onde pressionar
relief-paint-note = Depois que qualquer face de um modelo é pintada, a textura é pressionada somente nas faces pintadas, o resto do modelo mantém a própria malha, e a visualização mostra a textura só ali.
relief-paint-clear = Limpar áreas pintadas
relief-nothing-painted = Nada pintado para pressionar: pinte onde a textura vai, ou guarde o pincel para pressionar o modelo inteiro.
relief-image = Imagem
relief-image-note = A textura do próprio modelo vira geometria: o branco move a superfície para fora, o preto a deixa onde está. Ou escolha uma textura abaixo, ou uma imagem própria, para ladrilhar sobre qualquer modelo.
relief-picture-size = { $width } × { $height } px
relief-choose-another = Escolher outra
relief-choose-picture = Escolher uma imagem
relief-own = As texturas dos próprios modelos
relief-own-none = Nenhuma na plataforma: clique no quadrado para escolher uma textura
relief-own-textures = Usar as texturas dos próprios modelos
relief-tiling-note = A imagem é aplicada a partir dos três lados para os quais o modelo está voltado, e cada face a lê do lado para o qual está mais voltada.
relief-lattice-note = O relevo é cortado em uma grade de { $lattice } mm, e o modelo inteiro é refeito em malha nela. Uma profundidade negativa afunda a textura.
relief-no-texture = Nenhuma textura na plataforma. Ela é lida do arquivo de onde um modelo é aberto, e some depois de ser pressionada.
relief-textures =
    { $count ->
        [1] Textura
       *[other] { $count } texturas
    }
relief-cancelled = Aplicação do relevo cancelada
relief-press = Pressionar na superfície
relief-pressing-status = Pressionando o relevo
text-words = Texto
text-words-hint = O que escrever; uma nova linha começa uma segunda fileira
text-reading-fonts = Lendo as fontes instaladas neste computador…
text-find-family = Procurar uma fonte
text-no-family = Nenhuma fonte instalada tem esse nome
text-raised = Em relevo
text-sunk = Rebaixado
text-height = Altura das letras
text-depth = Profundidade
text-angle = Ângulo
text-flat = Plano
text-follow = Acompanhar a superfície
text-shape-note = As letras se projetam a profundidade para fora da face ou para dentro dela, medida a partir da face onde há um clique, e a acompanham no máximo até essa profundidade; em uma face curva, elas ficam planas.
text-follow-note = Cada letra é curvada sobre a face abaixo dela e se projeta a profundidade para fora dela ou para dentro dela por toda parte, por mais que a face se curve.
text-click-note = Pressione no modelo para posicionar o texto.
text-stamping = Gravando o texto
text-cancelled = Gravação do texto cancelada
text-nothing-under = não há modelo ali para escrever
text-done = Texto gravado em { $name }
text-bad-font = não foi possível ler esta fonte: { $reason }
text-missing-glyph = esta fonte não tem letra para { $character }
text-blank = não há nada para escrever
text-too-long = o texto é mais longo que os { $most } caracteres que um rótulo aceita
text-bad-size = as letras precisam de altura e profundidade
text-off-the-model = o texto não se apoia no modelo ali
relief-mode-texture = Textura
relief-mode-text = Texto
relief-mode-combine = Combinação
relief-mode-texture-note = Uma textura ou uma imagem pressionada na superfície dos modelos na plataforma.
relief-mode-text-note = Texto em relevo em um modelo ou rebaixado nele, onde há um clique.
relief-mode-combine-note = Os modelos escolhidos unidos em um só, um cortado de outro, ou o que eles têm em comum.
text-lettering = Letras
boolean-operation = Operação
boolean-models = Modelos
boolean-none-picked = Nada escolhido ainda.
boolean-models-note = Na ordem em que foram escolhidos. Clique em um modelo para escolhê-lo, e clique com Shift ou Cmd para adicionar o seguinte.
boolean-models-note-touch = Na ordem em que foram escolhidos. Ative “Vários” acima do modelo e depois toque em cada modelo que quer combinar.
boolean-role-kept = mantido
boolean-role-taken-out = removido
boolean-role-joined = unido
boolean-role-shared = parte comum mantida
boolean-union = União
boolean-difference = Subtração
boolean-intersection = Interseção
boolean-union-note = Os modelos escolhidos se tornam um modelo que contém tudo o que qualquer um deles contém.
boolean-difference-note = Os outros modelos escolhidos são retirados do que foi escolhido primeiro.
boolean-intersection-note = Só o que todos os modelos escolhidos contêm é mantido.
boolean-combine-none = Combinar
boolean-combine =
    { $count ->
        [one] Combinar { $count } modelo
       *[other] Combinar { $count } modelos
    }
boolean-combining = Combinando os modelos
boolean-cancelled = Combinação cancelada
boolean-pick-two = Escolha dois ou mais modelos na plataforma para combinar, segurando Shift ou Cmd.
boolean-pick-two-touch = Ative “Vários” acima do modelo e depois toque em dois ou mais modelos para combinar.
boolean-not-solid = o modelo não é um sólido fechado, então não pode ser cortado com exatidão; repare-o primeiro
boolean-nothing-left = os modelos combinados não deixam nada
boolean-failed = não foi possível combinar os modelos: { $reason }
boolean-done =
    { $count ->
        [one] { $count } modelo combinado em { $name }
       *[other] { $count } modelos combinados em { $name }
    }
boolean-done-sampled =
    { $count ->
        [one] { $count } modelo combinado em { $name } em uma grade de { $lattice } mm, pois um deles não era um sólido fechado
       *[other] { $count } modelos combinados em { $name } em uma grade de { $lattice } mm, pois um deles não era um sólido fechado
    }
job-thread-stopped-boolean = a tarefa de combinação parou sem terminar
job-thread-stopped-cut = a tarefa de corte parou sem terminar
job-thread-stopped-split = a tarefa de divisão parou sem terminar
job-thread-stopped-measure-walk = a tarefa de medição parou sem terminar
job-thread-stopped-plugs = a tarefa que corta os tampões parou sem terminar
job-thread-stopped-drill = a tarefa que corta os furos parou sem terminar
job-thread-stopped-text = a tarefa de gravação do texto parou sem terminar
job-model-changed = { $name } mudou enquanto estava sendo processado, então o resultado foi descartado
# Said after a relief, text or combination on a hollow model.
cavity-kept = A cavidade foi mantida como foi cortada.
cavity-cut-again = A cavidade foi cortada de novo, porque o modelo é um molde, tem o piso aberto ou foi redimensionado depois de ser tornado oco.

## app_menu.rs
# The menu macOS shows under the app's name; its rows use the words macOS gives them.

app-menu-about = Sobre o Encrust
app-menu-settings = Configurações…
app-menu-check-for-updates = Verificar atualizações…
app-menu-services = Serviços
app-menu-hide = Ocultar Encrust
app-menu-hide-others = Ocultar Outros
app-menu-show-all = Mostrar Tudo
app-menu-quit = Encerrar Encrust
app-menu-full-screen = Entrar em Tela Cheia
app-menu-window = Janela
app-menu-minimise = Minimizar
app-menu-zoom = Zoom
app-menu-bring-all-to-front = Trazer Tudo para a Frente
app-menu-help = Ajuda
# Opens the list of what Encrust can do, a page in the browser.
app-menu-encrust-help = Ajuda do Encrust
# Opens the sheet named by report-title.
app-menu-report = Relatar um problema…

## panels/title_bar.rs

menu-file = Arquivo
menu-edit = Editar
menu-view = Exibir
chip-machine = Impressora, { $name }
chip-resin = Resina, { $name }
chip-machine-tooltip = A impressora em que esta plataforma é impressa
chip-resin-untuned = A resina, não medida nesta impressora
chip-resin-tooltip = A resina
chip-layers = { $layer } µm · { $exposure } s
chip-settings = { $tool }, { $summary }
find-button = Buscar
find-tooltip = Buscar uma ferramenta, uma ação ou um modelo
# Tooltip of the button on a phone's top bar that opens the File, Edit and View menus.
bar-menu = Menu
# Tooltip of the "⋯" button on a phone's top bar: Redo, Find, Settings, Report a problem.
bar-more = Mais
bar-source = Código-fonte
bar-source-tooltip = O Encrust é software livre sob a AGPL-3.0; este é o código que ele executa
bar-close = Fechar
bar-restore = Restaurar
bar-maximise = Maximizar
bar-minimise = Minimizar
bar-restart-to-update = Reiniciar para atualizar
bar-restart-tooltip = Fechar a janela e iniciar a nova versão
bar-update-tooltip = Há uma nova versão: veja o que mudou
bar-update-percent = Atualizando · { $percent } %
update-sheet-title = Atualização
update-sheet-from-to = { $from } → { $to }
update-group-new = Novidades
update-released = lançada { $when }
update-size = { $mb } MB
update-later = Depois
update-downloading-of = Baixando · { $got } de { $total } MB
update-downloading = Baixando · { $got } MB
update-time-left = faltam cerca de { $seconds } s
update-step-download = Baixar
update-step-verify = Verificar a assinatura
update-step-install = Instalar
update-cancel = Cancelar
notice-release-out = O Encrust { $version } já está disponível
app-version = Encrust { $version }
name-numbered = { $name } { $number }
name-and-detail = { $name }, { $detail }
value-percent = { $value }%
printer-last-print = { $how }: { $file }
notice-release-and-more = { $first } e mais { $count }
notice-what-is-new = O que há de novo
notice-release-later = Depois: a pílula continua na barra superior
updates-release-found = Versão encontrada
updates-looking-block = Procurando
updates-every-change = Todas as alterações
updates-and-more = E mais { $count }.
updates-last-looked = Última verificação { $when }
bar-beta = Beta
bar-beta-tooltip = O Encrust está em beta: conte o que deu errado
menu-new-plate = Nova plataforma
menu-new-project = Novo projeto
menu-open-project = Abrir projeto…
menu-open-recent = Abrir recente
menu-save-project = Salvar
menu-save-project-as = Salvar como…
menu-export-models = Exportar modelos…
menu-export-without-supports = Exportar sem suportes…
# Why Export models cannot run.
menu-exporting-already = Os modelos já estão sendo exportados
menu-export-supports-growing = Os suportes ainda estão sendo gerados
menu-open-model = Adicionar modelo…
menu-open-test-print = Impressões de teste
menu-import-machine = Perfil da impressora…
menu-import-resin = Perfil de resina…
menu-machine-and-resin = Impressora e resina…
# Downloads the extension that lets a chat client on this computer prepare models with Encrust, and opens it, which installs it.
menu-chat-extension = Usar com um cliente de chat de IA…
menu-settings = Configurações…
menu-quit = Sair do Encrust
menu-nothing-recent = Nada aberto ainda
menu-arrange-plate = Organizar plataforma
menu-auto-orient-plate = Orientar plataforma automaticamente
menu-prepare = Preparar para impressão
menu-move-to-plate = Mover para a plataforma
menu-frame-view = Enquadrar visualização
menu-plate-grid = Grade da plataforma
menu-xray = Ver através dos modelos
menu-render = Mostrar como impresso
menu-depth-of-field = Profundidade de campo ao mostrar como impresso
menu-supports = Suportes
# View menu: how the supports are shown. Whole turns to tips alone while the view is from under the plate.
menu-supports-whole = Inteiros
menu-supports-tips = Somente pontas
# A ball on each contact and a line along the way its tip leaves the model.
menu-supports-contacts = Contatos e direção
# View tools: the supports button's tooltip in each of its three states; a click steps to the next.
view-supports-whole = Os suportes são mostrados inteiros
view-supports-tips = Somente as pontas dos suportes são mostradas
view-supports-contacts = Somente os contatos e a direção dos suportes são mostrados
menu-orthographic = Visualização ortográfica
menu-import = Importar
menu-clear-recent = Limpar a lista
menu-slicing-already = Uma plataforma já está sendo fatiada
# File menu: a file sliced earlier, by Encrust or another program, sent unchanged to the plate's printer.
menu-send-file = Enviar um arquivo fatiado…
# Tooltip of menu-send-file: the plate's printer, named; the file is picked after the click.
menu-send-file-to = O arquivo vai para { $name } sem alterações.
menu-pick-first = Escolha um modelo primeiro
menu-plate-empty = A plataforma está vazia
menu-camera = Câmera
menu-camera-perspective = Perspectiva
menu-camera-orthographic = Ortográfica
menu-show = Mostrar

## panels/support_fields.rs

support-contact = Contato
support-bite = Penetração
# How wide a sphere tip is where its cone leaves the ball.
support-neck = Pescoço
support-length = Comprimento
support-diameter = Diâmetro
support-clearance = Folga
support-trunk-cap = Limite do tronco
support-thickness = Espessura
support-flare = Alargamento
support-upper-depth = Profundidade superior
support-lower-depth = Profundidade inferior
support-max-length = Comprimento máximo
support-branch-angle = Ângulo do ramo
support-merge-within = Distância de união
support-longest-strut = Escora mais longa
support-tips-per-trunk = Pontas por tronco
support-margin = Margem
support-wall-slope = Inclinação da parede
support-span = Vão
support-first-at = Primeiro em
support-every = A cada
support-lift = Elevação
support-overhang = Balanço
support-contact-spacing = Espaçamento dos contatos
support-steep-contact-spacing = Em faces íngremes
support-density = Densidade
support-edge-offset = Recuo da borda
support-group-top = Topo
support-group-pillar = Pilar
support-group-bottom = Inferior
support-group-small-pillar = Pilar pequeno
support-group-branching = Ramificação
support-group-grid = Grade
support-group-raft = Raft
support-group-bracing = Contraventamento cruzado
support-group-automatic = Automático
support-shape-plane = Plano
support-shape-sphere = Esfera
support-foot-round = Redonda
support-foot-tapered = Afunilada
support-foot-prism = Prisma
support-foot-cube = Cubo
support-foot-skate = Patim
support-land-on-model = Apoiar no modelo
support-land-on-model-off = Um suporte com o modelo embaixo se inclina para o lado em direção à plataforma ou é descartado. Nada fica curado na peça.
support-thin-down = Afinar estes
support-thin-down-off = Um suporte que se apoia no modelo mantém a largura do pilar comum.
support-small-pillar-note = Usado onde um suporte vai de uma parte do modelo a outra. As duas extremidades afundam em uma superfície; um trecho mais longo mantém a largura comum.
support-no-branching = Cada ponta fica sobre uma coluna própria.
support-no-grid = Os troncos ficam onde as pontas se unem, onde quer que seja.
support-no-raft = As bases ficam diretamente sobre a plataforma.
support-no-bracing = Cada tronco fica isolado.
support-tip-help = A única parte que toca o modelo. Um contato mais largo segura melhor, mas deixa uma marca maior; a penetração o afunda para que não se solte durante a impressão. O comprimento é o cone da ponta até a coluna.
support-neck-help = O pescoço é onde o cone sai da esfera. Normalmente é o ponto mais estreito da ponta, então a ponta quebra ali primeiro: um pescoço mais largo segura melhor e a marca no modelo continua a mesma.
support-body-widths-help = O diâmetro é a espessura da coluna: mais grossa é mais rígida e usa mais resina. A folga é o ar que um suporte, incluindo a ponta, mantém de todas as superfícies ao lado dele, para não curar na peça. Onde não há espaço para tanto ar, o suporte fica mais perto, e a dica do botão “Gerar os suportes” diz quantos ficam assim. O limite do tronco é a largura máxima que um tronco pode atingir na base.
support-foot-help = A base prende o suporte à plataforma. Mais larga e espessa, adere mais e é mais difícil de remover; “Afunilada” e “Patim” deixam uma borda sob a qual a espátula entra. O alargamento é quanto a coluna se abre antes de encontrar a base.
support-branching-help = Pontas próximas se unem em troncos compartilhados, como uma árvore: menos colunas, menos resina e menos marcas na plataforma. Um ângulo de ramo maior une mais, mas inclina mais os ramos; pontas mais afastadas que a distância de união mantêm colunas próprias.
support-grid-help = Cada tronco fica sobre um nó de uma grade quadrada na plataforma, cada ponta se inclinando para o nó mais próximo a 45 graus e as pontas de um nó compartilhando um tronco. A floresta sai regular, contraventa de forma uniforme e é cortada em fileiras. Uma ponta que nenhum nó pode receber fica como ficaria sem a grade.
support-grid-spacing = Espaçamento
support-raft-help = Uma placa sobre a qual os suportes ficam em vez da plataforma: distribui o descolamento por uma única área e sai em uma só peça. “Grade” adere menos por sucção à plataforma, “Conectado” une uma almofada sob cada base. “Margem” é quanto ela avança além do modelo, e uma parede inclinada adere mais, mas ainda se solta com alavanca.
support-bracing-help = Escoras que ligam troncos altos para que não balancem quando uma camada descola. “Vão” é a maior distância que elas atravessam; “Primeiro em” e “A cada” definem a altura da primeira e o passo entre elas. Subindo por cada par, as zonas superior e inferior ocupam alguns níveis e o meio preenche o restante: um zigue-zague é uma escora por nível, uma cruz são duas. Um tronco alto deixado livre no topo recebe contrafortes: um par quando fica “Par acima” do seu contraventamento mais alto, um quando fica “Um acima” do segundo.
support-held-up-help = “Balanço” é quanto uma superfície pode se inclinar em relação à vertical antes de receber suportes: 90° é um teto, e um número menor gera mais suportes. O espaçamento dos contatos é a distância entre pontas sob uma face voltada diretamente para baixo, e o espaçamento em faces íngremes é a distância sob uma face inclinada logo além do ângulo de balanço; entre eles, acompanha o ângulo. A densidade multiplica quantos são colocados: 1 é o que o Encrust considera suficiente.
support-edge-offset-help = O recuo da borda mantém as pontas automáticas mais afastadas das bordas de uma face por esta distância, para a borda não lascar quando os suportes saem. Uma parte estreita demais para isso ainda recebe pontas, tão para dentro quanto couberem. O máximo é metade do espaçamento dos contatos, já com a densidade.
support-lift-help = A que altura o modelo fica acima da plataforma. Os suportes precisam de espaço embaixo dele, e as primeiras camadas aderem mais forte à plataforma, então uma peça impressa diretamente sobre ela é difícil de soltar.
support-raft = Raft sob as bases
support-raft-skates = Patins
support-raft-grid = Grade
support-raft-connected = Conectado
support-raft-hull = Casco
support-raft-rectangle = Retângulo
support-bracing = Contraventar troncos altos
support-bracing-fine-tune = Ajuste fino: todos os números em vez das predefinições
support-bracing-preset-none = Estes números são próprios. Escolha uma predefinição para recomeçar a partir de uma.
support-bracing-standard = Padrão
support-bracing-strong = Forte
support-bracing-tall = Alto
support-bracing-small = Pequeno
support-bracing-standard-help = Zigue-zagues até o topo, com cruz apenas no topo. Suficiente para a maioria das peças.
support-bracing-strong-help = Cruzado até o topo, desde a base. Para peças pesadas.
support-bracing-tall-help = Zigue-zagues entre dois níveis cruzados no topo e um na parte inferior, tão espessos quanto os troncos permitem. Para peças altas.
support-bracing-small-help = Cruzado até o topo com escoras finas. Para peças pequenas.
support-brace-top = Topo
support-brace-top-levels = Níveis superiores
support-brace-middle = Meio
support-brace-bottom = Inferior
support-brace-bottom-levels = Níveis inferiores
support-brace-zigzag = Zigue-zague
support-brace-cross = Cruz
support-buttress = Reforçar troncos altos com contrafortes
support-buttress-pair-above = Par acima
support-buttress-one-above = Um acima

## panels/settings/supports.rs

support-table-auto = Dimensionamento automático
support-tab-off = DESLIGADO
settings-save = Salvar
support-save-first = Salve o perfil primeiro: isto usa a última versão salva.
unsaved-title = Salvar as alterações em { $name }?
unsaved-what = As edições neste perfil ainda não foram salvas.
unsaved-discard = Descartar
support-table-manual = Manual
support-table-tip = Ponta
support-table-spacing = Espaçamento
support-cannot-add = não foi possível adicionar um perfil de suporte
support-pick-profile = Escolha um perfil de suporte.
support-reset = Restaurar padrões
support-reset-shipped-help = “Restaurar padrões” recoloca todos os números com os quais esta versão fornece o perfil e mantém seu nome; com seu nome padrão, ele passa a mudar a cada atualização. Um número em âmbar ainda não foi salvo; a seta ao lado recoloca o salvo. “Desfazer” reverte uma restauração.
support-reset-auto-help = “Restaurar padrões” recoloca todos os números com os quais esta versão fornece o perfil automático; a partir daí, ele muda a cada atualização. Um número em âmbar ainda não foi salvo; a seta ao lado recoloca o salvo. “Desfazer” reverte uma restauração.
support-reset-stock-help = “Restaurar padrões” recoloca os números com os quais um novo perfil começa e mantém seu nome. “Desfazer” reverte uma restauração.
support-cannot-save = não foi possível salvar o perfil de suporte

## panels/inspector/shape.rs

shape-part = Parte
shape-regular = Comum
shape-raft-own = O raft é do próprio modelo, trazido pelo projeto dele.
shape-raft-plate = O raft é da plataforma: todos os modelos ficam sobre ele.
shape-use-plate-raft = Usar o raft da plataforma
shape-use-profile-raft = Usar o raft de { $name }
shape-save = Salvar
shape-save-tooltip = Salvar sobre o perfil do qual estes números foram retirados
shape-save-as-new = Salvar como novo
shape-saved = Perfil de suporte salvo
# A menu item under Save: the group's profile was saved again, here or in Settings, since its supports were built.
shape-take-up-saved = Atualizar para o perfil salvo
shape-taken-up = Atualizado para o perfil salvo; os números alterados na plataforma foram mantidos
shape-cannot-take-up = não foi possível atualizar para o perfil salvo

## panels/support_diagram.rs

diagram-tip = Ponta
diagram-body = Corpo
diagram-base = Base
diagram-raft = Raft
diagram-brace = Escora
diagram-no-branching = sem ramificação
diagram-no-raft = sem raft
diagram-every = a cada { $value }
diagram-first = primeiro { $value }
diagram-no-bracing = sem contraventamento
diagram-brace-bottom = inferior
diagram-brace-middle = meio
diagram-brace-top = topo
diagram-max = máx. { $value }
diagram-model = modelo
diagram-plate = plataforma

## settings/recipes.rs

recipes-nothing-open = nenhuma receita está aberta
recipes-built-in-why = Uma receita integrada não pode ser alterada nem excluída; duplique-a para criar uma própria.
recipes-cannot-save = não foi possível salvar a receita
recipes-unreadable-why = o arquivo da receita contém erros
# The name a copy of a recipe starts with.
recipes-copy-name = { $name } cópia
# The name a new recipe starts with; numbered when one is already called that.
recipes-new-name = Nova receita
recipes-new-name-numbered = Nova receita { $number }

## panels/settings/recipes.rs

recipes-table-recipe = Receita
# Where a recipe is kept: one of the built-in ones, or the user's.
recipes-table-kept = Tipo
recipes-table-steps = Etapas
recipes-kept-built-in = Integrada
recipes-kept-yours = Própria
recipes-kept-broken = Contém erros
recipes-fix-first = Corrija o que está marcado em vermelho antes de salvar.
recipes-saved = Receita { $recipe } salva

## panels/settings/recipes/form.rs

recipes-built-in = Receita integrada
recipes-built-in-how = Duplique-a para obter uma cópia própria que possa ser alterada.
recipes-block-recipe = Receita
recipes-block-recipe-help = O nome é exibido na lista “Preparar para impressão”. Variáveis são números próprios que condições de etapas e configurações podem usar, por exemplo quanta resina tornar oco precisa economizar antes que um modelo seja tornado oco.
recipes-does-not-run = A receita não pode ser executada até ser corrigida
recipes-var-value = Valor
recipes-var-remove = Remover a variável
recipes-var-add = Adicionar uma variável
# The tooltip of the + before, between and after the steps, which adds one there.
recipes-step-add = Adicionar uma etapa
recipes-no-steps = A receita ainda não tem etapas.

## panels/settings/recipes/chain.rs

# The tooltip of the grip a step is dragged by to another place in the list.
recipes-step-drag = Arraste para mover a etapa
# What a folded step says of itself, each its own part of one line.
recipes-summary-off = Desativada
recipes-summary-when = Quando { $condition }
recipes-summary-skips = Ignorada se falhar
recipes-summary-set = { $count ->
    [one] { $count } configuração alterada
   *[other] { $count } configurações alteradas
}
recipes-summary-rules = { $count ->
    [one] { $count } regra
   *[other] { $count } regras
}

## panels/settings/recipes/step.rs

recipes-step-help = Etapas são executadas na ordem da lista, cada uma no modelo como as etapas anteriores o deixaram. “Quando” é uma condição sobre o modelo, como saves_ml >= 30; deixe vazio para sempre executar a etapa. “Em caso de falha” decide se uma etapa com falha interrompe a execução ou é ignorada. Uma configuração omitida usa seu padrão; um número ou interruptor também pode ser calculado por uma expressão. Regras alteram configurações quando sua condição é verdadeira; a primeira regra correspondente é usada.
recipes-step-up = Mover a etapa para cima
recipes-step-down = Mover a etapa para baixo
recipes-step-remove = Remover a etapa
# A condition: the step runs when it holds.
recipes-when = Quando
recipes-stop-if = Parar se
recipes-message = Mensagem
recipes-on-fail = Em caso de falha
recipes-on-fail-stop = Parar
recipes-on-fail-skip = Ignorar
recipes-retry = Adicionar suportes às ilhas encontradas
# A condition: the islands are supported again while it holds.
recipes-retry-while = Enquanto
recipes-retry-max = Tentativas máximas
# Rules that choose other settings for the step.
recipes-choose = Regras
recipes-rule-remove = Remover a regra
recipes-rule-add = Adicionar uma regra
# What an empty condition box says: the step runs always.
recipes-when-empty = Sempre
# What an empty Stop if box says: the gate never stops the run.
recipes-stop-if-empty = Nunca
recipes-retry-while-empty = por exemplo islands > 0
recipes-rule-when-empty = por exemplo height_mm > 120
recipes-conditions-help = Uma condição compara valores e números com < <= > >= == !=, combina-os com && (e), || (ou) e ! (não), e pode calcular com + - * / e min, max, abs e clamp. O botão ao lado de uma condição lista todos os valores que podem ser usados.
recipes-step-help-repair = Reparar corrige a malha para que possa ser fatiada: fecha furos e volta as faces para fora. “Método” define o rigor.
recipes-step-help-orient = A orientação gira o modelo na plataforma. “Objetivo” define o que manter baixo: suportes, a tração no filme ou o tempo de impressão. “Inclinação máxima” limita quanto o modelo pode se inclinar.
recipes-step-help-hollow = Tornar oco remove o interior do modelo e deixa uma parede com a espessura informada, para economizar resina.
recipes-step-help-drain = Furos de drenagem permitem que a resina escoe de um modelo oco: onde uma busca encontra que funcionam, ou nos pontos informados.
recipes-step-help-supports = Suportes adiciona suportes sob o modelo usando um perfil de suporte.
recipes-step-help-check = A verificação fatia a plataforma e procura ilhas, resina presa e uma tração forte no filme. Condições podem usar islands, peel_n e support_ml somente após uma verificação.
recipes-step-help-arrange = A organização dispõe os modelos na plataforma com o espaçamento informado.
recipes-step-help-save = Salvar fatia a plataforma em um arquivo na pasta informada e pode enviá-lo à impressora.
recipes-step-help-gate = Uma condição de parada interrompe a execução e exibe sua mensagem quando “Parar se” é verdadeiro.
recipes-step-help-pause = Uma pausa exibe sua mensagem e aguarda até “Continuar” ser pressionado.

## panels/settings/recipes/setting.rs

recipes-setting-set = Definir
recipes-setting-default = Restaurar o padrão
recipes-setting-expression = Calcular com uma expressão
# Said of a setting left out of a step: the engine's default stands.
recipes-setting-left-out = Padrão
recipes-point-remove = Remover o ponto
recipes-point-add = Adicionar um ponto
recipes-set-method = Método
recipes-set-goal = Objetivo
recipes-set-max-tilt = Inclinação máxima
recipes-set-clean-surface = Superfície limpa
recipes-set-wall = Parede
recipes-set-mode = Modo
recipes-set-infill = Preenchimento
recipes-set-keep-solid = Manter sólido se mais fino que
# Where the drain holes go: found by the search, or at the points given.
recipes-set-at = Posicionamento
recipes-set-points = Pontos
recipes-set-diameter = Diâmetro
recipes-set-depth = Profundidade
recipes-set-vent = Furo de ventilação
recipes-set-plugs = Tampões
recipes-set-profile = Perfil de suporte
recipes-set-cavity = Suportes na cavidade
recipes-set-spacing = Espaçamento
recipes-set-only-in-the-way = Mover apenas o que estiver no caminho
recipes-set-drill-cups = Furar ventosas
recipes-set-hold-levers = Sustentar pescoços fracos
recipes-set-folder = Pasta
recipes-set-name = Nome do arquivo
recipes-set-send = Enviar para a impressora
# What an empty expression box says.
recipes-expression-empty = por exemplo height_mm / 50
recipes-word-repair = Reparar
recipes-word-close-holes = Fechar furos
recipes-word-wrap = Envolver
recipes-word-deep = Reparo profundo
recipes-word-auto = Automático
recipes-word-fewest-supports = Menos suportes
recipes-word-least-peel = Menor tração
recipes-word-shortest-print = Impressão mais curta
recipes-word-inside = Por dentro
recipes-word-outside = Por fora
recipes-word-open-floor = Piso aberto
# Drain holes drilled at the points the recipe gives.
recipes-word-points = Nos pontos

## panels/settings/recipes/names.rs

# Headings of the names a condition can read.
recipes-names-model = O modelo
recipes-names-measured = Após uma verificação
recipes-names-yours = Variáveis próprias
recipes-names-functions = Funções
recipes-names-your-value = Variável própria, { $value }
recipes-names-min = O menor de dois
recipes-names-max = O maior de dois
recipes-names-abs = Valor absoluto
recipes-names-clamp = Limitado a um intervalo
recipes-names-height = Altura, mm
recipes-names-width = Largura, mm
recipes-names-depth = Profundidade, mm
recipes-names-volume = Volume, ml
recipes-names-surface = Área de superfície, cm²
recipes-names-faces = Número de faces
recipes-names-sound = A malha não tem defeitos
recipes-names-defects = Número de defeitos da malha
recipes-names-turned = Virado manualmente
recipes-names-hollow = O modelo é oco
recipes-names-saves-ml = Resina economizada ao tornar oco, ml
recipes-names-saves-share = Proporção de resina economizada ao tornar oco
recipes-names-worth-hollowing = Tornar oco vale a pena
recipes-names-fits = Cabe na área de impressão
recipes-names-trapped = Bolsões de resina presa, contando furos de drenagem
recipes-names-islands = Ilhas sem suporte
recipes-names-peel = Maior tração no filme, N
recipes-names-support-ml = Resina nos suportes, ml

## panels/settings/presets.rs

presets-depth = Profundidade
presets-taper = Conicidade
presets-empty =
    { $kind ->
        [hollow] Ainda não há perfil de oco. Guarde um da linha Perfil da ferramenta ou importe um.
       *[drain] Ainda não há perfil de drenagem. Guarde um da linha Perfil da ferramenta ou importe um.
    }
presets-open-tool =
    { $kind ->
        [hollow] Abrir a ferramenta Oco
       *[drain] Abrir a ferramenta Drenagem
    }
presets-none = Nenhum
presets-cannot-rename = não foi possível renomear o perfil

## panels/inspector/presets.rs

presets-unsaved = Não salvo
presets-edited = · editado
presets-new-name = Minhas configurações
presets-none-saved = Nenhum salvo ainda
presets-delete-named = Excluir { $name }
presets-deleted =
    { $kind ->
        [hollow] Perfil de oco excluído
       *[drain] Perfil de drenagem excluído
    }

## panels/settings/machines/resins.rs

resins-type = Tipo
resins-layer = Camada
resins-bottom = Base
resins-every = Todas as resinas
resins-by-hand = A exposição e as camadas do frasco ou do site do fabricante da resina
resins-add = Adicionar uma resina
resins-from-file = Um arquivo fatiado para esta impressora (.goo, .ctb, …) ou um perfil de resina (.cfgx, .ini), ou solte um aqui
resins-import = Importar uma resina
resins-all-types = Todos os tipos
resins-from-pool = Do conjunto
resins-delete = Excluir esta resina
resins-all-here = Todas as resinas disponíveis já estão nesta impressora.
resins-none-here = Ainda não há resina nesta impressora. Adicione uma com “Adicionar uma resina” acima.
resins-row-in-hand = A plataforma imprime com esta resina. Clique duas vezes para editá-la.
resins-row = Clique duas vezes para editá-la.
resins-take-off = Remover desta impressora
resins-use = Usar esta resina

## files.rs

filter-model = Modelo
filter-mesh = Malha
filter-sliced = Arquivo fatiado
filter-model-or-project = Modelo ou projeto
filter-project = Projeto Encrust
filter-printer-profile = Perfil de impressora
filter-resin = Perfil de resina ou arquivo fatiado
filter-picture = Imagem
filter-profile = Perfil

## panels/settings/resin.rs

resin-density = Densidade
resin-layer-height = Altura da camada
resin-bottom-lift-speed = Velocidade de elevação da base
resin-bottom-retract-speed = Velocidade de retração da base
resin-buffer = Buffer
resin-buffer-help = Um trecho lento que o firmware da impressora executa por conta própria: ao longo desta altura perto da cuba, move-se nesta velocidade e depois aguarda antes de iluminar a camada. Gravado no arquivo; a impressora parte dos números do fabricante.
resin-buffer-on = Usar o buffer
resin-buffer-height = Altura do buffer
resin-buffer-speed = Velocidade do buffer
resin-buffer-light-off = Espera após o buffer
resin-bottom-light-off = Pausa sem luz da base
resin-resin = Resina
resin-exposure-on = Exposição na { $printer }
resin-waits = Esperas
resin-compensation = Compensação
resin-cannot-save = não foi possível salvar a resina
resin-cannot-rename = não foi possível renomear a resina
resin-colour = Cor
resin-per = por
resin-per-kg = kg
resin-per-litre = l
resin-light-off-delay = Pausa sem luz
resin-rest-times = Tempos de repouso
resin-waits-note = Contados no tempo de impressão e gravados no arquivo.
resin-carried = Transferido de { $exposure } s a { $from } mm para { $to } mm.
resin-light-power = Potência da luz
resin-bottom-power = Potência da base
resin-transition-note = Linear: cada camada { $step } s mais curta que a abaixo dela.
limit-takes-between = Esta impressora aceita { $low }–{ $high } { $unit }.
limit-takes-from = Esta impressora aceita { $low } { $unit } ou mais.
limit-takes-up-to = Esta impressora aceita no máximo { $high } { $unit }.
limit-advised-between = O fabricante recomenda { $low }–{ $high } { $unit }.
limit-advised-from = O fabricante recomenda { $low } { $unit } ou mais.
limit-advised-up-to = O fabricante recomenda no máximo { $high } { $unit }.
limit-why-thin-layer = Uma camada mais fina significa mais camadas e uma impressão mais longa.
limit-why-few-bottom-layers = Com menos camadas de base, a impressão pode se soltar da plataforma.

## panels/settings/resin/motion.rs

# A group heading: the plate's move up off the film after each layer.
motion-lift = Elevação
# A group heading: the plate's move back down to the film.
motion-retract = Retração
motion-bottom-lift = Elevação das camadas de base
motion-bottom-retract = Retração das camadas de base
# A distance row under Lift or Retract: the stretch of the move nearest the film.
motion-near-film = Perto do filme
motion-near-film-speed = Velocidade perto do filme
# A distance row under Lift: the stretch after the one near the film.
motion-further-up = Mais acima
motion-further-up-speed = Velocidade mais acima
# A distance row under Retract: the stretch before the one near the film.
motion-down = Descida
motion-down-speed = Velocidade de descida
# Column headings over a motion group's boxes: how far a stretch runs, and how fast.
motion-distance = Distância
motion-speed = Velocidade
motion-two-speeds-help = Cada movimento ocorre em dois trechos, em duas velocidades. A elevação é lenta perto do filme e mais rápida mais acima; a retração é rápida na descida e lenta perto do filme. Defina o segundo trecho (mais acima na elevação, perto do filme na retração) como { $zero } e o movimento mantém uma única velocidade.

## panels/settings/compensation.rs

comp-every-second-layer = A cada duas camadas
comp-unaccounted = Não contabilizado por camada
comp-shrinkage = Contração
comp-from-measured = Calcular a partir de uma peça medida
comp-tolerance = Tolerância
comp-bottom-tolerance = Tolerância da base
comp-print-time = Tempo de impressão
comp-from-print = Calcular a partir de uma impressão concluída
comp-shrinkage-title = Contração a partir de uma peça medida
comp-layer-time-title = Tempo não contabilizado de uma impressão
comp-shrinkage-note = Uma peça de teste impressa a 100 %, curada e medida fria.
comp-drawn = Desenhado
comp-measured = Medido
comp-scale = Escala
comp-use-these = Usar estes
comp-limit = O campo aceita de { $least } a { $most } { $unit }, então será mantido em { $kept }.
comp-same-print = Os dois tempos da mesma impressão.
comp-predicted = Previsto
comp-actual = Real
comp-per-layer = Por camada
comp-use-this = Usar este
comp-hours = horas
comp-minutes = minutos
comp-seconds = segundos

## panels/inspector/layers.rs

layers-cusp = Cúspide
layers-thinnest = Camada mais fina
layers-from = De
layers-to = Até
layers-thickest = Camada mais espessa
layers-bands =
    { $count ->
        [one] { $count } faixa
       *[other] { $count } faixas
    }
layers-by-height = Por altura
layers-levels = { $count } níveis
layers-levels-blur = { $count } níveis, { $blur } px de desfoque
layers-all-greys = Todos os tons de cinza
layers-all-greys-blur = Todos os tons de cinza, { $blur } px de desfoque
# Aside of the "Edge smoothing" heading: the look ("Off", "8 levels") with the note that layer steps are smoothed too.
layers-with-steps ={ $edges }, degraus suavizados
layers-edge-smoothing = Suavização das bordas
layers-edge-note = Tons de cinza na borda da máscara, para esconder os degraus dos pixels.
layers-look = Aparência
layers-number = Número
layers-anti-aliased = Máscaras com anti-aliasing
look-off = Desligada
look-sharp = Nítida
look-balanced = Equilibrada
look-soft = Suave
look-off-line = Máscaras brutas
look-sharp-line = Texto nítido
look-balanced-line = A padrão
look-soft-line = Curvas orgânicas
layers-by-hand = Os números foram definidos manualmente. Escolha uma aparência para substituí-los.
layers-open-printer = Abrir configurações da impressora
layers-planes = Planos por camada
layers-planes-note = um detalhe mais fino que uma camada sobrevive, nesse número de vezes o corte
layers-height-help = Camadas mais finas mostram menos degraus em superfícies curvas, mas levam mais tempo: o tempo aumenta com o número de camadas. A altura adaptativa corta camadas finas onde a superfície curva e espessas onde ela é reta.
layers-round-grey = Limitar tons de cinza da borda
layers-grey-levels = Níveis de cinza
layers-edge-blur = Desfoque da borda
layers-blur-note = um desfoque amplo também escurece a parede dentro da borda; um ou dois pixels é o habitual
layers-smooth-steps = Suavizar degraus das camadas
layers-smooth-steps-note = A borda de um balanço é escurecida tanto mais quanto menos da camada ela preenche, então uma parte inferior rasa esmaece de camada em camada em vez de formar degraus. Os topos mantêm os degraus.
layers-thickest-reached = A camada mais espessa alcançada tem { $thickest } µm, não { $asked } µm, então uma camada normal leva { $exposure } s em vez de { $resin } s.
layers-adaptive = Altura adaptativa
layers-adaptive-refused = Esta impressora avança a plataforma pela altura do cabeçalho, então nenhuma camada pode ter altura própria.
layers-no-bands = Cada camada usa a exposição da resina. Uma faixa a substitui em uma altura.
layers-bands-note = O bloco de base mantém a própria exposição da resina, independentemente do que uma faixa indique.
layers-bands-refused = Esta impressora lê apenas o cabeçalho, então a exposição não pode variar por altura.
layers-add-band = Adicionar uma faixa
layers-band = Faixa { $index }
layers-remove-band = Remover esta faixa

## panels/settings/printer.rs

printer-panel-width = Largura do painel
printer-panel-height = Altura do painel
printer-lit-width = Largura iluminada
printer-lit-height = Altura iluminada
printer-volume-x = Volume X
printer-volume-y = Volume Y
printer-volume-z = Volume Z
printer-per-layer = Configurações por camada
printer-variable-height = Altura de camada variável
printer-manufacturer = Fabricante
printer-display = Tela
printer-build-volume = Área de impressão
printer-output = Saída
printer-firmware = Firmware
printer-browser-unsupported = Este navegador não permite que uma página acesse as impressoras da sua rede. O Chrome e o Edge permitem; aqui, um arquivo fatiado é baixado.
printer-edited-copy = Suas edições em uma impressora que esta versão também inclui como padrão. Os campos alterados mantêm seus valores; todos os outros campos acompanham cada lançamento.
printer-use-shipped = Usar o perfil padrão
printer-cannot-put-back = não foi possível restaurar o perfil padrão
printer-cannot-save = não foi possível salvar a impressora
printer-grey-min = Tom de cinza de borda mais escuro
printer-grey-max = Tom de cinza de borda mais claro
printer-grey-range-full = Cada tom de cinza de borda é gravado como está.
printer-grey-range-spread = Um tom de cinza de borda é elevado ao mais escuro e depois distribuído até o mais claro; o preto e o branco total permanecem como estão.
printer-pitch = { $x } × { $y } µm por pixel
printer-mirror = Espelhamento
printer-mirror-normal = Normal (LCD)
printer-mirror-lcd = Espelhado (LCD)
printer-mirror-dlp = Projetor DLP
# "Normal", "LCD mirror" and "DLP normal" are the names a maker's slicer shows; keep them in English.
printer-mirror-normal-note = Para uma tela LCD que recebe cada camada sem espelhamento, o que o fatiador do fabricante chama de Normal.
printer-mirror-lcd-note = Para uma tela LCD que recebe cada camada espelhada da esquerda para a direita, como a maioria das impressoras LCD, o que o fatiador do fabricante chama de LCD mirror.
printer-mirror-dlp-note = Para um projetor DLP, o que o fatiador do fabricante chama de DLP normal.
printer-mirror-wrong = A escolha errada imprime o modelo espelhado.
printer-inset = Margem da plataforma
printer-inset-min-x = Margem na borda −X
printer-inset-max-x = Margem na borda +X
printer-inset-min-y = Margem na borda −Y
printer-inset-max-y = Margem na borda +Y
printer-inset-note = Um modelo dentro da faixa é marcado e ainda é fatiado inteiro.
printer-per-layer-on = A exposição e o movimento são lidos de cada camada; o .goo chama isso de modo advance.
printer-per-layer-off = Cada camada é impressa com os números do cabeçalho, e a impressora faz a rampa do bloco de base por conta própria.
printer-variable-height-note = Desligado significa que a plataforma avança pela altura do cabeçalho, então uma pilha adaptativa é recusada.
printer-output-note = O formato em que se fatia para esta impressora, tanto ao salvar quanto ao enviar.

## network.rs

network-advice-app = Se a impressora estiver ligada, o macOS pode estar impedindo o Encrust de acessar a rede local: permita em Ajustes do Sistema, Privacidade e Segurança, Rede Local.
network-advice-terminal = Se a impressora estiver ligada, o macOS pode estar impedindo esta janela de acessar a rede local. Iniciada a partir de um terminal, ela tem a permissão desse terminal: inicie-a pelo Terminal.app, permita seu terminal ou editor em Ajustes do Sistema, Privacidade e Segurança, Rede Local, ou execute-a como aplicativo com `cargo xtask app`.
network-advice-browser = Permita que esta página acesse a rede local nas configurações do site, abertas pelo ícone à esquerda do endereço, e depois faça a busca novamente.
network-not-reached = ainda sem acesso
network-printing = { $printer } está imprimindo { $file }
network-busy = { $name } está em uso: { $state }
network-prusa-sl1 = Uma impressora Prusa imprime .sl1; defina isso como saída desta impressora.
network-sending = Enviando para { $name }
network-not-answering = { $name } não está respondendo
network-takes-no-files = { $printer } não aceita arquivos pela rede
network-lists-no-printer = { $printer } não lista nenhuma impressora na rede
network-starting = Iniciando { $file } em { $name }
network-sent = { $file } está em { $printer }
network-cancelled = Transferência cancelada
network-usb-only = Somente USB

## panels/settings/printer/connection.rs

connection-usb-note = O que é fatiado é salvo em um arquivo e levado em um pendrive.
connection-protocol = Protocolo
connection-printers = Impressoras
connection-found = Encontradas nas proximidades
found-add = Adicionar
connection-scanning = Buscando…
connection-scan-again = Buscar novamente
connection-add = Adicionar
connection-address-hint = Adicionar por endereço, 192.168.1.42
connection-none-listed = Nenhuma ainda: marque-as abaixo ou adicione uma pelo endereço.
# In a browser, where nothing is found nearby and each printer is typed in.
connection-none-typed = Nenhuma ainda: adicione uma impressora pelo endereço.
connection-browser-note = Uma página não pode buscar impressoras na rede. Digite o endereço que a impressora mostra nas configurações de rede. Na primeira vez, o navegador pergunta se esta página pode acessar dispositivos na sua rede local: permita.
# PrusaLink is a protocol's name.
connection-prusa-in-browser = Uma página não pode enviar um arquivo pelo PrusaLink. Use o aplicativo de desktop ou baixe o arquivo e leve-o em um pendrive.
connection-speaks = Usa { $theirs }, não { $ours }
connection-not-found = Não encontrada na rede
connection-not-looked = Ainda não buscada
connection-take-off = Remover da lista desta impressora
connection-looking = Buscando impressoras na rede
connection-all-listed = Todas as impressoras encontradas estão listadas.
connection-other-model = Outro modelo, diferente do deste perfil
connection-add-all = Adicionar todas as { $count } deste modelo
connection-set-up-here = Configurar nesta janela
connection-forget-login = Esquecer o login de { $host }
connection-set-up-another = Configurar outra
connection-login-note = O login fica nas configurações desta janela, não no perfil.
connection-password = senha
connection-api-key = ou uma chave de API

## panels/printer_card.rs

card-open-printer = Abrir a impressora
card-search-failed = Não foi possível realizar a busca em nenhuma rede
card-nothing-answered = Nada respondeu em { $address }
card-destination-several = A impressora para a qual este perfil envia; pressione para ver as outras que ela lista e uma nova busca
card-not-answering = Não está respondendo
card-connecting = Conectando
card-not-asked = Ainda não consultada
card-paused = Pausada
card-ready = Pronta
card-stopped-error = Parada: { $error }
card-finished = Concluída
card-stopped = Parada
card-last-print = Última impressão
card-layer-of = Camada { $layer } de { $count }
card-light-source = Fonte de luz
card-hood = Tampa
card-celsius = { $name } { $value } °C
card-almost-done = Quase concluída
card-minutes-left = faltam { $minutes } min
card-hours-left = faltam { $hours } h
card-time-left = faltam { $hours } h { $minutes } min

## panels/slice.rs

slice-to = Fatiar para .{ $extension }
slice-tooltip = Rasterizar a plataforma em um arquivo imprimível
slice-send-tooltip = Rasterizar a plataforma e enviar o arquivo para a impressora
slice-all = Fatiar todas as { $count } plataformas para .{ $extension }
# Plates on printers writing different containers: each file takes its printer's own.
slice-all-files = Fatiar todas as { $count } plataformas
# Each plate goes to the printer on the network it prints on.
slice-send-all = Enviar todas as { $count } plataformas…
# The Send plates sheet: where each plate goes before Send all starts.
send-plates-title = Enviar plataformas
# A plate's row: its name and how many models it holds.
send-plates-plate = { $name } · { $count ->
        [one] 1 modelo
       *[other] { $count } modelos
    }
# The resin box of a plate whose printer has no resin set up.
send-plates-no-resin = Escolher uma resina
# The run picks the first machine of the plate's printer that no other plate takes.
send-plates-first-free = Primeira livre
# A plate whose printer takes files only on a drive, not over the network.
send-plates-no-network = Sem rede
send-plates-summary = { $count } de { $total ->
        [one] 1 plataforma
       *[other] { $total } plataformas
    } para { $printers ->
        [one] 1 impressora
       *[other] { $printers } impressoras
    }
send-plates-send = Enviar { $count ->
        [one] 1 plataforma
       *[other] { $count } plataformas
    }
# The foot of the Send plates sheet while no plate has a printer to go to yet.
send-plates-count = { $count } de { $total ->
        [one] 1 plataforma
       *[other] { $total } plataformas
    }
# Why Send cannot start: every plate is switched off.
send-plates-none = Ativar uma plataforma para enviar
slice-every-tooltip = Todas as plataformas com um modelo: { $count }
slice-send = Fatiar e enviar
# The send primary once the plate as it stands is sliced: the file goes as it is, not sliced twice.
slice-send-sliced = Enviar
slice-send-sliced-tooltip = Enviar o arquivo fatiado para { $name } sem fatiar novamente
slice-start-tooltip = Iniciar a impressão do arquivo que chegou a { $name }
slice-start-print = Iniciar impressão
slice-saved-instead = { $why }; o arquivo será salvo em vez disso.
slice-cannot-send = não foi possível fatiar a pilha para enviar
slice-slicing = Fatiando
slice-cannot-slice-into = não foi possível fatiar para { $path }

## slicing.rs

slicing-cannot-read-profiles = não foi possível ler seus perfis em { $dir }
slicing-cannot-read-profiles-browser = não foi possível ler seus perfis neste navegador
slicing-select-resin = Selecionar uma resina
slicing-pick-machine = Escolha uma impressora para saber para qual painel fatiar.
slicing-add-resin = Adicione uma resina a esta impressora: uma exposição é medida na sua impressora.
slicing-nothing-visible = Nada visível na plataforma para fatiar.
slicing-supports-growing = Os suportes ainda estão sendo gerados.
# Why a run over every plate cannot start, naming the plate by its number in the plate bar.
slicing-plate-cannot = Plataforma { $number }: { $reason }
slicing-plate-no-printer = Plataforma { $number } não tem impressora
slicing-steps-by-header = Esta impressora avança a plataforma pela altura de camada do cabeçalho.
slicing-one-for-the-stack = Um arquivo .{ $format } tem uma exposição e uma altura de camada para toda a impressão, então remova as faixas de exposição e desligue a altura adaptativa.
slicing-no-printer = nenhum perfil de impressora está carregado
slicing-no-resin = nenhuma resina foi escolhida, e a exposição é medida, não vem como padrão
slicing-nothing-visible-error = nada visível na plataforma para fatiar
slicing-supports-growing-error = os suportes ainda estão sendo gerados
slicing-no-format = { $path } não indica nenhum formato de arquivo fatiado
slicing-clipped = , { $count } camadas cortadas na borda do painel
slicing-wrote = Gravado { $path } : { $layers } camadas, { $volume } ml, { $weight } g{ $cost }{ $clipped }
slicing-cancelled = Fatiamento cancelado

## panels/destination.rs

slice-speaks-other = { $name } usa { $theirs }, mas este perfil envia por { $ours }: defina a rede dela nas configurações da impressora.

## hollow.rs

hollow-nothing-visible = Nada visível na plataforma para tornar oco.
hollow-nothing-visible-error = nada visível na plataforma para tornar oco
hollow-done =
    { $count ->
        [0] Nada na plataforma para tornar oco
        [one] { $count } modelo tornado oco, economizando { $saved } ml
       *[other] { $count } modelos tornados ocos, economizando { $saved } ml
    }
hollow-cancelled = Operação de tornar oco cancelada

## orient.rs

orient-nothing-visible = Nada visível na plataforma para orientar.
orient-nothing-visible-error = nada visível na plataforma para orientar
orient-pose = Posição { $index } de { $count }
orient-stepped =
    { $count ->
        [0] Nenhuma outra posição boa: altere a predefinição, os suportes ou a elevação para buscar novamente
        [one] { $count } modelo colocado na próxima boa posição
       *[other] { $count } modelos colocados na próxima boa posição
    }
orient-turned =
    { $count ->
        [0] Tudo já está na posição em que imprime melhor
        [one] { $count } modelo girado
       *[other] { $count } modelos girados
    }
orient-seated =
    { $count ->
        [one] { $turned }; { $count } está sobre a plataforma
       *[other] { $turned }; { $count } estão sobre a plataforma
    }
orient-others =
    { $count ->
        [one] { $turned }; Oriente automaticamente de novo para { $count } outra posição boa
       *[other] { $turned }; Oriente automaticamente de novo para { $count } outras posições boas
    }
orient-supports-ml = { $value } ml de suportes
orient-pull = { $value } N de tração
orient-tall = { $value } mm de altura

## prepare.rs

prepare-nothing-visible = Nada visível na plataforma para preparar.
prepare-busy = Aguarde até que a tarefa atual na plataforma termine.
prepare-running-why = Aguarde o fim de “Preparar para impressão”.
prepare-step-orient = Orientando
prepare-step-repair = Reparando
prepare-step-hollow = Tornando oco
prepare-step-drain = Procurando furos de drenagem
prepare-step-supports = Colocando suportes
prepare-step-cavity = Colocando suportes na cavidade
prepare-step-scan = Verificando a drenagem
prepare-step-check = Verificando as camadas
prepare-step-arrange = Organizando a plataforma
prepare-step-save = Salvando o arquivo
prepare-step-pause = Aguardando você
# What a paused run says when the recipe's pause gives no message of its own.
prepare-paused = “Preparar para impressão” está pausado
prepare-check-unread = Não foi possível verificar as camadas
prepare-save-no-printer-to-send = Nenhuma impressora para enviar o arquivo
prepare-cancelled = “Preparar para impressão” cancelado; a plataforma voltou ao que era
prepare-ended = “Preparar para impressão” parou; as alterações feitas até aqui foram mantidas
prepare-gate-held = A receita parou nesta etapa
prepare-step-cannot-run-yet = A etapa { $step } ainda não funciona aqui
prepare-done =
    { $count ->
        [one] { $count } modelo preparado para impressão
       *[other] { $count } modelos preparados para impressão
    }

## prepare/recipes.rs

prepare-recipe-missing = não há receita { $recipe }
# The window's line over the recipe's own error, which stays in English.
prepare-recipe-cannot-run = a receita { $recipe } não pode ser executada
# The kind of a recipe's step, a noun naming what the step does.
recipe-kind-repair = Reparo
recipe-kind-orient = Orientação
recipe-kind-hollow = Oco
recipe-kind-drain = Furos de drenagem
recipe-kind-supports = Suportes
recipe-kind-check = Verificação
recipe-kind-arrange = Organização
recipe-kind-save = Salvamento
# A step that ends the run when its condition holds.
recipe-kind-gate = Condição de parada
recipe-kind-pause = Pausa

## relief.rs

relief-nothing-visible = Nada visível na plataforma para pressionar uma textura.
relief-no-textures = Nenhum destes modelos tem uma textura. Escolha uma imagem para repetir sobre eles, ou abra um OBJ com sua imagem ao lado, ou um 3MF com uma dentro dele.
relief-nothing-to-press = nada na plataforma tem uma textura para pressionar
relief-done =
    { $count ->
        [one] Pressionados { $depth } mm de relevo em { $count } modelo
       *[other] Pressionados { $depth } mm de relevo em { $count } modelos
    }
relief-done-coarsened =
    { $count ->
        [one] Pressionados { $depth } mm de relevo em { $count } modelo; { $coarsened } saiu em uma grade mais grossa do que a precisão pediu
       *[other] Pressionados { $depth } mm de relevo em { $count } modelos; { $coarsened } saiu em uma grade mais grossa do que a precisão pediu
    }
relief-picked-picture = { $name } é a imagem a pressionar

## panels/inspector/position.rs

position-global = Global
position-local = Local
position-move = Mover
position-move-reset = Voltar ao meio da plataforma
position-move-along = Mover ao longo de { $axis }
position-rotation = Girar
position-rotation-reset = Voltar à forma como o modelo foi importado
position-rotation-about = Rotação em torno de { $axis }
position-scale = Escala
position-scale-reset = Voltar ao tamanho com que o modelo foi importado
position-size = Tamanho
position-ratio = Proporção
position-keep-proportions = Manter proporções
position-axis-size = Tamanho em { $axis }
position-axis-ratio = Proporção em { $axis }
position-place = Posicionar
position-on-plate = Na plataforma
position-centre = Centralizar
position-scale-to-fit = Ajustar escala para caber
position-lift = Elevar da plataforma
position-click-face = Escolher uma face
position-lay-on-face = Apoiar sobre a face
position-auto-orient = Orientar automaticamente
position-limit-tilt = Limitar inclinação
position-limit-tilt-note = Mantém a rotação dentro deste número de graus em relação à posição atual do modelo; 0 o deixa como está.
position-max-tilt = Inclinação máxima
position-clean-surface = Superfície limpa
position-clean-surface-about = Mantém os suportes fora de onde o modelo aparece e depois busca a predefinição entre essas posições. Uma posição que mostra alguns contatos a mais por muito mais da predefinição é oferecida ao lado da escolha. Onde nada está pintado, o que aparece é lido da forma: faces abertas e detalhadas.
position-paint-shown = Pintar
position-paint-shown-clear = Limpar
orient-looking = Avaliando as formas de apoiar
orient-proving = Imprimindo as melhores para comparar
orient-cancelled = Orientação automática cancelada
orient-preset-supports = Suportes
orient-preset-peel = Descolamento
orient-preset-shortest = Tempo
orient-preset-auto = Automático
orient-preset-supports-hint = A menor quantidade de resina em suportes, em qualquer posição.
orient-preset-peel-only-hint = A menor tração no filme; ventosas e ilhas não são ponderadas.
orient-preset-shortest-only-hint = O menor número de camadas; ventosas e ilhas não são ponderadas.
orient-preset-auto-hint = Suportes, tração e tempo de impressão equilibrados: nenhum abre mão de muito pelos outros.
position-mirror-across = Espelhar em relação a { $axis }
position-mirror-copy = Espelhar uma cópia
position-place-about = “Na plataforma” apoia o modelo na plataforma; “Centralizar” o move para o meio da plataforma; “Apoiar sobre a face” gira a face clicada para baixo, sobre a plataforma; “Espelhar” inverte os modelos escolhidos, ou cópias deles apoiadas ao lado deles.

## panels/inspector/paint.rs

paint-brush = Pincel
paint-surface-angle = Ângulo da superfície
paint-inside = Interior
paint-hint-point = Clique para colocar, clique com Shift para uma linha a partir do último, clique com Alt para remover.
paint-hint-point-touch = Toque para colocar. Acima do modelo, ative “Linha” para uma linha a partir do último, ou “Remover” para retirar um.
paint-hint-paint = Arraste para pintar, clique com Cmd e Shift em uma superfície, Alt para apagar.
paint-hint-paint-touch = Arraste para pintar. Acima do modelo, ative “Superfície” para pintar uma superfície inteira com um toque, ou “Apagar” para retirar a pintura.
paint-hint-block = Arraste para bloquear, clique com Cmd e Shift em uma superfície, Alt para apagar.
paint-hint-block-touch = Arraste para bloquear. Acima do modelo, ative “Superfície” para bloquear uma superfície inteira com um toque, ou “Apagar” para retirar os bloqueios.
paint-hint-erase = Arraste para retirar pintura e bloqueios, clique com Cmd e Shift em uma superfície.
paint-hint-erase-touch = Arraste para retirar pintura e bloqueios. Ative “Superfície” acima do modelo, e um toque limpa uma superfície inteira.
paint-fill-help = Como uma área preenchida é sustentada: “Borda” ao longo da sua aresta, “Interior” no restante. “Deslocamento” é a distância para dentro em que cada um começa — a borda a partir da aresta, o interior a partir da borda. Uma segunda borda fica dentro da primeira para áreas planas grandes. O interior é disposto em grade, em anéis que seguem a borda, ou espalhado. Cada um pode ser construído com um perfil próprio, ou com o grupo em uso. Espaçamento menor é mais denso e sustenta melhor, mas deixa mais marcas.
paint-rim = Borda
paint-line-spacing = Espaçamento das linhas
paint-offset = Deslocamento
paint-second-rim = Segunda borda
paint-second-rim-gap = Dentro da primeira
paint-pattern-grid = Grade
paint-pattern-rings = Anéis
paint-pattern-random = Aleatório
paint-profile = Perfil
paint-profile-in-hand = Grupo em uso
paint-fill = Preencher áreas pintadas
paint-filled =
    { $count ->
        [0] As áreas pintadas não tinham onde colocar um suporte
        [one] Áreas pintadas preenchidas com { $count } suporte
       *[other] Áreas pintadas preenchidas com { $count } suportes
    }
paint-clear-blocked = Limpar áreas bloqueadas
paint-clear-both = Limpar áreas pintadas e bloqueadas
paint-clear-painted = Limpar áreas pintadas
paint-dropped =
    { $count ->
        [one] { $name } e { $count } suporte removidos
       *[other] { $name } e { $count } suportes removidos
    }

## panels/inspector/drain.rs

drain-hole-size = Tamanho do furo
drain-trapped-resin = Resina presa
drain-opening = Abertura
drain-raft-opening-note = Clique no modelo ou no raft dele para colocar um, clique com Alt em um furo para retirá-lo. Cada um é cortado no momento em que é colocado, oco ou não, e um clique no fundo de um furo continua o furo através dele. Suportes nunca são cortados: um clique passa através deles.
drain-raft-opening-note-touch = Toque no modelo ou no raft dele para colocar um; para retirar um, ative “Remover” acima do modelo e toque no furo. Cada um é cortado no momento em que é colocado, oco ou não, e um toque no fundo de um furo continua o furo através dele. Suportes nunca são cortados: um toque passa através deles.
drain-fact =
    { $count ->
        [one] { $count } bolsão
       *[other] { $count } bolsões
    }
drain-fact-unchecked = Não verificado
drain-dig = Escavar o canal ({ $count } pontos)
drain-dig-tooltip = Um tubo do tamanho do furo passa sob cada ponto, aberto apenas nas suas duas extremidades.
drain-dug =
    { $count ->
        [one] { $count } canal escavado
       *[other] { $count } canais escavados
    }
drain-check-again = Verificar novamente
drain-check = Verificar drenagem
drain-check-tooltip = Corta a plataforma e segue o ar através dela, procurando resina sem saída.
drain-cancelled = Verificação de drenagem cancelada
# A word in the tight companion button beside Check drainage: drills the holes found for you.
drain-auto = Auto
drain-auto-tooltip = Procura um furo de drenagem e um furo de ventilação para cada bolsão de resina presa nos modelos selecionados, e faz aqueles que uma nova verificação confirmar que deixam a resina sair.
drain-auto-looking = Procurando furos de drenagem
drain-hole = Furo
drain-channel = Canal
drain-channel-note = Cada pressão no modelo adiciona um ponto; o canal assume a largura e o contorno do furo e passa sob todos eles, aberto apenas nas suas duas extremidades.
drain-sizes-note = A profundidade é medida da superfície para dentro. Uma conicidade abaixo de 1 torna-o um cone.
drain-round = Redondo
drain-polygon = Polígono
drain-sides = Lados
drain-turn = Giro
drain-polygon-note = Os cantos ficam sobre o tamanho do furo e o giro é medido a partir do nível. Em uma parede lateral, gire-o até um canto ficar no topo: um teto pontudo imprime sem ceder.
drain-plugs = Tampões
drain-plugs-switch-note = Enquanto isto estiver ativado, cada furo feito ganha um tampão na plataforma ao lado do seu modelo assim que é cortado: o que o furo retirou da parede, mais estreito em toda a volta pela folga, com a face externa seguindo a superfície para fechar rente. Enquanto estiver desativado, furos novos não ganham tampão, e os tampões já na plataforma permanecem.
drain-plug-gap = Folga por lado
drain-plug-drift = A compensação de tolerância da resina está desativada, então o tampão é desenhado { $drift } mm mais largo por lado para imprimir nesta folga.
drain-plug-name = { $name } (tampão { $index })
drain-plugs-failed = Não foi possível cortar os tampões para os furos de drenagem.
drill-refused = Os furos em { $name } são cortados por aproximação: não foi possível ler o modelo como um sólido, mesmo reparado, então eles podem cortar também o que estiver dentro deles.
drain-plugs-closed = { $count ->
    [one] Um furo não ganha tampão: a folga por lado é tão larga quanto a sua boca.
   *[other] { $count } furos não ganham tampão: a folga por lado é tão larga quanto as suas bocas.
}
drain-plugs-sampled = { $count ->
    [one] Um tampão segue a superfície apenas aproximadamente: não foi possível ler o modelo como um sólido, mesmo reparado.
   *[other] { $count } tampões seguem a superfície apenas aproximadamente: não foi possível ler o modelo como um sólido, mesmo reparado.
}
drain-plugs-aside = { $count ->
    [one] Um tampão não encontra espaço livre na plataforma e fica além da borda direita da plataforma.
   *[other] { $count } tampões não encontram espaço livre na plataforma e ficam além da borda direita da plataforma.
}
drain-none-cut = Nenhum furo e nenhum canal cortados ainda.
drain-clear-cuts =
    { $count ->
        [one] Limpar { $count } corte
       *[other] Limpar { $count } cortes
    }
drain-nothing-trapped = Nada está preso: a resina consegue sair de todos os modelos na plataforma.
drain-not-checked = Ainda não verificado
drain-not-checked-why = A verificação encontra as cavidades de onde a resina não consegue sair.
drain-held = { $volume } ml não conseguem sair
drain-held-note = Ela cura dentro e adiciona peso que o descolamento precisa puxar. Cada bolsão é pintado de vermelho sob o raio X, e cada um precisa de um furo próprio.
drain-holes-placed =
    { $count ->
        [one] { $count } furo colocado
       *[other] { $count } furos colocados
    }
drain-drill-each = Fazer um furo em cada um
drain-lowest-point = Cada furo entra no ponto mais baixo do seu bolsão.
drain-pocket = bolsão { $index }
drain-drill = Furar
drain-drill-tooltip = Um furo no ponto mais baixo deste bolsão

## updates.rs

update-error-fetch = não foi possível buscar { $url }
update-error-feed = o feed de atualização não é legível
update-error-version = `{ $version }` não é uma versão de lançamento
update-error-foreign = o feed aponta para fora dos lançamentos deste projeto: { $url }
update-error-signature = o download não está assinado com a chave de lançamento do Encrust
update-error-signed = a assinatura é de `{ $found }`, não de `{ $expected }`
update-error-archive = não foi possível descompactar o arquivo baixado
update-error-missing = o arquivo baixado não contém `{ $name }`
update-error-replace = não foi possível substituir { $path }
update-error-package = o gerenciador de pacotes recusou o novo pacote: { $said }
update-error-password = o sistema não deu permissão para instalar; baixe o novo pacote na página da versão
update-error-cancelled = o download foi cancelado
update-error-store = a Microsoft Store não respondeu
update-no-build = Esta versão não tem compilação para esta plataforma.
update-cannot-check = não foi possível verificar atualizações
update-installed = Encrust { $version } está instalado
update-close-others = Feche as outras janelas e ferramentas do Encrust e depois reinicie.
update-cannot-install = não foi possível instalar o Encrust { $version }
update-cannot-open-store = não foi possível abrir a Microsoft Store

## updates/install.rs

update-dev-build = Uma compilação de desenvolvimento é atualizada compilando-a.
update-no-exe = Não foi possível localizar o programa em execução.
update-by-store = Esta cópia é atualizada pela Microsoft Store.
update-by-package = Esta cópia é atualizada baixando o novo pacote.
# macOS: the app was opened from a disk image or from Downloads, where it cannot be replaced.
update-move-app = Para atualizar o Encrust, mova-o para a pasta Aplicativos e abra-o de lá.

## panels/settings/updates.rs

updates-by-store = A Microsoft Store mantém esta cópia atualizada.
updates-store-link = Encrust na Microsoft Store
updates-daily = Procurar uma nova versão uma vez por dia
updates-privacy = Uma solicitação por dia ao GitHub pela versão mais nova. Ela contém a versão desta compilação e nada mais, e o GitHub vê o seu endereço. Nada é baixado nem instalado até você solicitar.
updates-check-now = Verificar agora
updates-looking = Procurando uma nova versão
updates-newest = Esta é a versão mais nova.
updates-installing = Baixando e verificando a assinatura
updates-restart-now = Reiniciar agora
updates-in-store = Atualizar na Microsoft Store
updates-install = Baixar e instalar
updates-skip = Ignorar esta versão
updates-release-page = Página da versão

## panels/start.rs

start-title = Iniciar uma plataforma
# The button in the page's corner, for the snow and the string of lights together.
start-decorations-off = Desativar a decoração
start-decorations-on = Ativar a decoração
start-setup = { $machine } · { $resin } · { $layer } µm
start-zone = Abrir um modelo ou um projeto
start-drop-here = Solte um modelo ou um projeto
start-drop-formats = STL, OBJ, 3MF, um arquivo fatiado, ou um projeto .encrust
start-open-model = Abrir um modelo
start-open-project = Abrir um projeto
start-recent = Recentes
start-test-prints = Impressões de teste
start-clear-recent = Limpar a lista
start-models =
    { $count ->
        [one] { $count } modelo
       *[other] { $count } modelos
    }
start-nothing-recent = Nada aberto ainda. Um modelo ou projeto aberto é mostrado aqui.
start-test-print = Impressão de teste
start-gone = { $path } não está mais lá
# A test print's tile, before it is fetched.
start-download = Baixar
# A test print's tile, while it is fetched and its size is not known yet.
start-downloading = Baixando
# Why a fetched test print could not be put on disk; the reason follows in English.
start-download-write = não foi possível gravar { $path }
# A test print that could not be fetched, and why.
start-download-failed = { $name } não foi baixado: { $error }
start-project = Projeto

## panels/unreadable_profiles.rs

notice-unreadable =
    { $count ->
        [one] Um dos seus perfis não pôde ser lido e foi deixado de fora
       *[other] { $count } dos seus perfis não puderam ser lidos e foram deixados de fora
    }
notice-unreadable-file = { $path }: { $reason }
notice-reset-profiles = Restaurar para o padrão
notice-delete-profiles = Excluí-los

## panels/stage_notice.rs

notice-cutting-preview = Cortando as camadas para pré-visualizar
notice-finding-walk = Encontrando o caminho mais curto pela superfície
notice-exporting = Exportando os modelos
# A project file being written; $name is its file name.
notice-saving-project = Salvando { $name }
notice-drain-reading = Lendo o modelo em busca dos seus furos e tampões
notice-drain-drilling = Fazendo os furos
notice-drain-plugs = { $count ->
    [one] Cortando o tampão
   *[other] Cortando { $count } tampões
}
notice-drain-stopped = Parado: os furos permanecem, cortados aproximadamente, e os novos não ganham tampão.
# $step is one of the prepare-step messages: what the run is doing now.
notice-preparing = Preparando para impressão: { $step }
# Moves a paused Prepare for print on to its next step.
notice-prepare-continue = Continuar
# Tries the failed step of a waiting Prepare for print again and goes on.
notice-prepare-retry = Tentar novamente
# Tooltip of the close square on a waiting Prepare for print's notice.
notice-prepare-end = Parar aqui e manter a plataforma como está agora
# A waiting run's notice. $number is the recipe's step it waits at, $why the reason it waits.
notice-prepare-waits-at = Etapa { $number }: { $why }
notice-broken-one = { $name } está danificado
notice-broken-several = { $count } modelos nesta plataforma estão danificados
notice-repair = Reparar
notice-repair-all = Reparar todos
notice-keep-as-is = Manter como está
notice-no-printer-resin = Nenhuma impressora ou resina ainda
notice-no-printer = Nenhuma impressora ainda
notice-no-resin = Nenhuma resina nesta impressora ainda
notice-no-resin-why = O fatiamento precisa dos tempos de exposição.
notice-no-printer-why = O fatiamento precisa da tela e da área de impressão de uma impressora.
notice-set-up = Configurar
notice-put-away = Guardar
# A file made in a browser on a tablet or a phone; $name is its file name.
notice-ready-one = { $name } está pronto
notice-ready-several = { $count ->
    [one] { $count } arquivo está pronto
   *[other] { $count } arquivos estão prontos
}
notice-ready-how = Salve-o ou envie-o para outro aplicativo
# Opens the system's share sheet.
notice-ready-share = Compartilhar
# Beside Share: saves the file on the device through the browser.
notice-ready-download = Baixar
notice-ready-put-away = Guardar sem salvar
# A cut into parts was asked for, but some of its cuts would be made with no joint.
notice-cut-plain = { $count ->
    [one] { $count } corte ficaria sem encaixe
   *[other] { $count } cortes ficariam sem encaixe
}
# $cuts is the numbers of those cuts, as in the Cuts list: "2, 5".
notice-cut-plain-which = { $count ->
    [one] Corte { $cuts }: altere ou desative o seu encaixe, ou mova o corte
   *[other] Cortes { $cuts }: altere ou desative os seus encaixes, ou mova os cortes
}
# Makes the cut into parts though those cuts get no joint.
notice-cut-anyway = Cortar mesmo assim
# A slice was held back: what the browser lets Encrust use would not hold it.
notice-slice-short = O fatiamento pode ficar sem memória
# Both are megabytes: what the slice takes, and what is left.
notice-slice-short-by = Precisa de cerca de { $needs } MB, { $free } MB livres
# Both of the above in one line, for a recipe's run that stops at it.
notice-slice-short-told = O fatiamento pode ficar sem memória: precisa de cerca de { $needs } MB, { $free } MB livres
# Slices the plate though the memory may run out.
notice-slice-anyway = Fatiar mesmo assim
# Over a copy of a plate Encrust kept while it was not saved, from a run that ended without closing.
notice-recover = A última execução terminou sem salvar
notice-recover-when = Copiado { $when }
# The name of the project file the plate belonged to, and how long ago it was copied.
notice-recover-of = { $name }, copiado { $when }
notice-recover-restore = Restaurar
notice-recover-discard = Descartar a cópia
notice-recover-discard-again = Pressione o X novamente para descartar

## project.rs

project-save-and-close = Salvar e fechar
project-save-and-new = Salvar e iniciar um novo projeto
project-close-without-saving = Fechar sem salvar
project-new-without-saving = Iniciar um novo projeto sem salvar
project-save-and-open = Salvar e abrir o outro projeto
project-open-without-saving = Abrir o outro projeto sem salvar
project-cannot-open = não foi possível abrir o projeto { $path }
project-opened-note = { $path } aberto; { $note }
# $count is how many projects opened together with it were not opened.
projects-left-out = { $count ->
    [one] Um projeto foi aberto; mais { $count } ficou de fora, pois uma janela comporta um projeto por vez.
   *[other] Um projeto foi aberto; mais { $count } ficaram de fora, pois uma janela comporta um projeto por vez.
}
# $release is the version number of the newer Encrust, such as 0.12.0.
project-opened-newer = O projeto { $path } foi salvo por uma versão mais nova, Encrust { $release }: configurações que esta versão não conhece são deixadas de fora, e “Salvar” pede um novo nome.
# $release is the version number of the newer Encrust, such as 0.12.0.
project-save-newer = O projeto { $path } foi salvo por uma versão mais nova, Encrust { $release }, e não é sobrescrito: escolha um novo nome para a plataforma.
project-cannot-draw = não foi possível desenhar a imagem do projeto
project-cannot-write = não foi possível gravar o projeto { $path }
project-write-lost = a tarefa que gravava o projeto parou sem terminar
project-unsaved = Esta plataforma tem alterações que não estão em um arquivo de projeto.
project-recovered = Plataforma restaurada como o Encrust a copiou por último; ainda não está salva.
# $names lists support groups, comma separated. "Update to the saved profile" is the menu item under Save.
project-supports-behind = Grupos de suportes cujo perfil foi salvo novamente desde que este projeto foi salvo: { $names }. Escolha “Atualizar para o perfil salvo” em “Salvar” para atualizá-los.
project-keep-working = Continuar trabalhando

## project/state.rs

project-missing-printer = a impressora { $printer } nomeada nele não está entre as suas, então a sua permanece
project-missing-resin = a resina { $resin } nomeada nele não está entre as suas, então a sua permanece
project-missing-both = a impressora { $printer } e a resina { $resin } nomeadas nele não estão entre as suas, então as suas permanecem

## autosave.rs

autosave-cannot-write = Não foi possível manter uma cópia da plataforma não salva: { $reason }

## panels/section.rs

view-model = Modelo
view-side-by-side = Modelo e camada lado a lado
view-mask = Máscara da camada
section-pause = Pausar
section-of = de { $count }
section-no-layers = Sem camadas
section-no-layers-yet = Sem camadas ainda
section-height-of = { $height } de { $top } mm
section-type-layer = Digite uma camada para ir até ela
section-layer-field = Camada { $layer }, digite uma camada para ir até ela
section-go-to-issue = { $issue } na camada { $layer }: clique para ir até ela
section-slider = Camada, de { $count }
section-nothing-to-cut = Nada na plataforma para cortar ainda
section-layers-range = Camadas { $first } a { $layer }

## panels/settings/confirm.rs

confirm-cannot-undo = Isto não pode ser desfeito.
confirm-click-again = Pressione novamente para continuar
confirm-asked-delete = Excluir?
confirm-asked-take-off = Retirar?
confirm-asked-stop = Parar?
confirm-machine-stays = A impressora permanece na biblioteca, então pode ser adicionada novamente com os números que esta versão traz.
confirm-untouched-resin = Nada foi digitado nela, então ela não é mantida no conjunto.
confirm-stays-in-pool = Ela permanece no conjunto, para esta ou qualquer outra impressora recuperar.
confirm-stays-measured = Ela permanece no conjunto, medida em { $printers }.
confirm-comes-off = Ela também sai de { $printers }.
confirm-reset-unreadable = Restaurar os perfis que não puderam ser lidos
confirm-delete-unreadable = Excluir os perfis que não puderam ser lidos
confirm-reset-named = Descartar as suas cópias de { $names } e usar as que esta versão traz?
confirm-reset = Restaurar
confirm-reset-own-gone = Perfis próprios que não puderam ser lidos também são excluídos, pois nada padrão os substitui: { $names }.
confirm-delete-own-named = Excluir { $names }? São seus, não puderam ser lidos, e nada padrão os substitui.
confirm-delete = Excluir

## panels/report.rs

report-what-happened = O que aconteceu, e o que você esperava em vez disso
report-steps = Como reproduzir
report-title = Relatar um problema
report-stays-here = Nada é enviado daqui, e o seu modelo nunca está no relatório.
report-crashed = O Encrust fechou por causa de um erro da última vez
report-crashed-why = Diga abaixo o que você fez logo antes. O erro já está no relatório.
report-include = Adicionar ao relatório
report-handed-why = O formulário de issue abriu no seu navegador. Se o campo “Report from Encrust” estiver vazio, cole o relatório lá.
# The tooltip of Open an issue.
report-open-issue-tooltip = Abre o formulário de issue no GitHub com o relatório preenchido, e também copia o relatório
report-include-profiles = Os perfis de impressora e resina
report-include-settings = Como os painéis de ferramentas estão configurados
report-include-plate = Quanto está na plataforma
report-the-report = O relatório
report-open-issue = Abrir uma issue
report-copy = Copiar o relatório
report-copied = O relatório está na sua área de transferência
report-save = Salvar como arquivo
report-cannot-write = não foi possível gravar o relatório em { $path }
report-cannot-hand-over = não foi possível entregar o relatório

## sliced.rs

sliced-no-panel = o arquivo não informa o tamanho do painel e nenhuma impressora com esse painel é conhecida; escolha primeiro a impressora para a qual ele foi fatiado
sliced-no-layers = { $name } não tem camadas
sliced-layer-unreachable = a camada { $layer } de { $name } está onde nenhuma impressora alcança
sliced-cannot-decode = não foi possível decodificar a camada { $layer } de { $name }
sliced-no-pixel = { $name } não acende nenhum pixel

## scene.rs

defect-open = A superfície não está fechada; arestas sem nada do outro lado: { $count }
defect-degenerate = faces sem área: { $count }
defect-duplicate = faces desenhadas duas vezes: { $count }
note-folded = arestas com faces dobradas umas sobre as outras (fatiadas como estão): { $count }
repaired-faces-removed = Reparado: faces colapsadas ou duplicadas removidas — { $count }
repaired-flipped = Reparado: faces viradas para o lado certo — { $count }
repaired-inverted = Reparado: cascas viradas para fora — { $count }
scene-plate-name = Plataforma { $index }
scene-copy-numbered = { $name } cópia { $count }
# The scope-* messages are what a tool works on, set into the tooltips of the Hollow,
# Supports and Relief buttons as their { $scope }.
scope-selected-one = o modelo selecionado
scope-selected = os { $count } modelos selecionados
scope-plate-one = o único modelo na plataforma
scope-plate = todos os { $count } modelos na plataforma

## panels/scene_panel.rs

models-broken = Danificado
# A model standing into another model, or its supports into one.
models-meets = Encosta
# The models it meets, by name, joined by commas.
models-meets-names = Encosta em { $names }. Clique para ir até onde eles se encostam.
models-title = Modelos
# Tooltip of the Models button in a narrow window; counts the models of every plate.
models-button = { $count ->
    [one] { $count } modelo no projeto
   *[other] { $count } modelos no projeto
}
# The button on a phone that opens the list of models; counts the models of every plate.
models-count = Modelos · { $count }
# Tooltip of the cross that closes that list on a phone; the models stay in the project.
models-close = Fechar a lista de modelos
models-selected = Selecionados: { $count }
models-picked = escolhidos: { $count }
models-project = · { $name }
models-arrange = Organizar a plataforma
models-duplicate = Duplicar { $count } modelos
models-array = Matriz
models-columns = Colunas
models-rows = Linhas
models-lay-out = Dispor
models-show = Mostrar { $name }
# The edit that made a model, one or two words after the file name in the model's row; keep it short.
models-step-lower = Inferior
models-step-upper = Superior
models-step-dowel = Pino { $index }
models-step-part = Parte { $index }
models-step-plug = Tampão { $index }
models-import-found = O que a importação encontrou

## samples.rs

sample-detail = Teste de detalhe
sample-detail-about = Espigões, saliências em três ângulos e os balanços da marca, tudo sem suportes.
sample-exposure = Verificação de exposição
sample-exposure-about = Pinos e aletas quebram com exposição insuficiente; ranhuras e furos se fecham com exposição excessiva.
sample-surface = Acabamento de superfície
sample-surface-about = Uma cúpula e uma coluna mostram os degraus dos pixels e o anti-aliasing; uma rampa mostra as camadas.
sample-fit = Calibre de encaixe
sample-fit-about = Pinos de 0,3 mm menor a 0,1 mm maior que um furo de 6 mm, o mais curto é o menor: quais entram.
sample-crustling = Crustling
sample-crustling-about = O mascote do projeto: uma pequena tartaruga de pedra com cristais crescendo para fora da casca, com 30 mm de largura. Suas garras, faces afiadas dos cristais e placas com cavidades mostram quão fino é o detalhe que sua resina e suportes conseguem manter. Baixado do repositório do projeto no primeiro clique, cerca de 9 MB.
# A test print that could not be made into a file to open; the reason follows in English.
sample-cannot-open = não foi possível abrir { $name }: { $reason }

## job.rs

job-rasterising = Rasterizando
job-thread-stopped = a tarefa de fatiamento parou sem terminar
job-cancelling = Cancelando
job-progress = { $stage } camada { $done } de { $total }
job-working = { $stage }…

## job/pipeline.rs

job-cannot-start-threads = não foi possível iniciar as tarefas de fatiamento
job-cannot-slice = não foi possível fatiar o modelo
job-cannot-measure = não foi possível medir a pilha

## panels/inspector.rs

# Tooltip of the cross on a tool's card: closes the card and goes back to Select.
inspector-close = Fechar a ferramenta
inspector-about-select = Selecione um modelo e depois mova, gire, dimensione, deite e espelhe o modelo.
inspector-about-measure = Selecione dois pontos ou duas faces planas em um modelo.
inspector-about-hollow = Corte uma cavidade para economizar resina e aliviar o descolamento.
inspector-about-drain = Permita a saída da resina de um modelo oco.
inspector-about-cut-tool = Divida um modelo ao longo de um plano, ao longo de uma linha desenhada nele ou em suas partes.
inspector-about-relief = Pressione uma textura na superfície de um modelo, escreva texto nele ou combine modelos em um só.
inspector-about-supports = Sustente o que fica suspenso sobre o nada.
inspector-about-repair = O que está errado na superfície dos modelos e o reparo que a fecha, vira ou envolve.
inspector-about-check = O que vai falhar na impressora, com a camada em que falha.
inspector-about-print-settings = Como esta plataforma é cortada e exposta. Ela parte das configurações da impressora e da resina, e o que você alterar aqui vale só para esta plataforma: abrir um projeto, iniciar um novo, adicionar uma plataforma ou reiniciar volta a adotá-las. Para alterar o ponto de partida de todas as plataformas, edite a impressora ou a resina em “Configurações”.

## web/files.rs

web-cannot-open-dialog = não foi possível abrir a caixa de diálogo de arquivos: { $error }
web-cannot-hand-over = não foi possível entregar { $name }: { $error }
web-cannot-keep = o navegador não consegue manter o arquivo fatiado para enviá-lo: { $error }
web-cannot-read = não foi possível ler { $name }: { $error }
web-nothing-to-open = nada para abrir entre os arquivos selecionados; selecione um arquivo .{ $extensions }

## preview/picture.rs

preview-no-stack = nenhuma pilha fatiada para pré-visualizar
preview-no-plate = nenhuma plataforma para pré-visualizar
preview-cannot-cut-under = não foi possível cortar a camada abaixo da que está sendo pré-visualizada
preview-not-in-stack = a camada { $index } não está na pilha
preview-cannot-rasterise = não foi possível rasterizar a camada em z = { $z } mm

## panels/printer_card/controls.rs

controls-stop-cost = Uma impressão interrompida não pode ser retomada.
controls-film = Filme de liberação { $lifts } de { $max } elevações
controls-copy = Copiar
controls-camera-off = Desligar a câmera
controls-rtsp = O fluxo é RTSP: abra o endereço em um reprodutor que o aceite.
controls-camera = Fluxo da câmera

## import.rs

import-and-more = { $first } e mais { $count }
import-cancelled = Abertura cancelada
import-no-extension = { $name } não tem extensão de arquivo
import-cannot-load = não foi possível carregar { $name }
import-no-vertices = { $name } não tem vértices

## repair.rs

repair-gone = { $name } não está mais na plataforma
repair-kept = { $name } não pôde ser reparado sem deixar mais problemas, então ficou como veio
repair-nothing = { $name } não tinha mais nada para reparar
repair-no-patch = { $name }: contornos sem remendo que os feche — { $count }
repair-done = { $name } reparado: { $what }
repair-done-open = { $name } reparado: { $what }; contornos que não puderam ser fechados: { $count }
repair-closed-holes =
    { $count ->
        [one] { $count } furo fechado
       *[other] { $count } furos fechados
    }
repair-dropped-faces =
    { $count ->
        [one] { $count } face desenhada duas vezes removida
       *[other] { $count } faces desenhadas duas vezes removidas
    }
repair-stitched-seams =
    { $count ->
        [one] { $count } emenda costurada
       *[other] { $count } emendas costuradas
    }
repair-dropped-shells =
    { $count ->
        [one] { $count } resíduo que não envolvia nada removido
       *[other] { $count } resíduos que não envolviam nada removidos
    }

repair-cancelled = Reparo cancelado
repair-failed = não foi possível reparar { $name }: { $reason }
repair-turned-faces =
    { $count ->
        [one] { $count } face virada
       *[other] { $count } faces viradas
    }
repair-removed-supports =
    { $count ->
        [one] { $count } suporte removido
       *[other] { $count } suportes removidos
    }
# Supports shaped by hand that the mended surface stood in the way of, or took the footing of.
repair-regrew-supports =
    { $count ->
        [one] { $count } suporte editado à mão gerado de novo
       *[other] { $count } suportes editados à mão gerados de novo
    }
# After several models were repaired together, none losing a support but some regrowing one:
# $mended of the $total came out sound.
repair-several = Reparados { $mended } de { $total } modelos
# The same where $count supports were removed from the models in all.
repair-several-removed-supports =
    { $count ->
        [one] Reparados { $mended } de { $total } modelos, removido { $count } suporte
       *[other] Reparados { $mended } de { $total } modelos, removidos { $count } suportes
    }
# $said is what was done or why it was not, as "Dropped 1 shell of Bust" or "Repair cancelled".
repair-and-removed-supports =
    { $count ->
        [one] { $said }; { $count } suporte foi removido
       *[other] { $said }; { $count } suportes foram removidos
    }
# $said as in the message before; the supports are those shaped by hand.
repair-and-regrew-supports =
    { $count ->
        [one] { $said }; { $count } suporte editado à mão foi gerado de novo
       *[other] { $said }; { $count } suportes editados à mão foram gerados de novo
    }
# Said beside a Repair button before it is pressed.
repair-may-remove-supports = O reparo remove os suportes que ficarem sem superfície.
repair-wrapped = envolvido em uma única superfície
repair-not-wrapped = não envolvido, pois as cascas não se unem exatamente

## panels/inspector/repair.rs

repair-mode-model = Modelo: encontre o que está errado e repare
repair-mode-faces = Faces: vire, remova e ligue manualmente
repair-shells-title = Cascas
repair-shells-one = Selecione um modelo para listar suas cascas.
repair-shells-note = Cada parte do modelo cujas faces se unem. Um clique em uma a seleciona e leva a câmera até ela; o olho a oculta da vista enquanto esta lista estiver aberta, para ver o que está atrás ou dentro dela; a lixeira a remove de imediato. Os botões no cabeçalho selecionam todas as cascas com menos de um centésimo da área da maior, ou invertem a seleção.
repair-listing = Listando as cascas
repair-shell = Casca { $number }
repair-shell-faces =
    { $count ->
        [one] { $count } face
       *[other] { $count } faces
    }
repair-shell-faces-open =
    { $count ->
        [one] { $count } face, aberta
       *[other] { $count } faces, abertas
    }
repair-drop-shell = Remover esta casca
repair-drop-shells =
    { $count ->
        [one] Remover { $count } casca
       *[other] Remover { $count } cascas
    }
repair-pick-small = Selecionar as cascas pequenas
repair-pick-invert = Inverter a seleção
repair-pick = Selecionar
repair-pick-faces = Faces
repair-pick-edges = Arestas
repair-pick-faces-note = Arraste o pincel sobre um modelo para selecionar faces, com Alt para soltá-las; Cmd e Shift juntos selecionam uma superfície inteira, até onde ela não gira mais que o ângulo. “Virar” as vira do avesso, “Excluir” as remove.
repair-pick-faces-note-touch = Arraste o pincel sobre um modelo para selecionar faces. Acima do modelo, ative “Soltar” para retirar faces da seleção ou “Superfície” para selecionar uma superfície inteira, até onde ela não gira mais que o ângulo. “Virar” as vira do avesso, “Excluir” as remove.
repair-pick-edges-note = Selecione duas arestas abertas, desenhadas ao redor dos furos, e “Ligar” cria faces entre elas, com a mesma orientação das faces ao lado delas. Uma terceira seleção solta a primeira.
repair-brush = Pincel
repair-brush-radius = Raio
repair-flood-angle = Ângulo da superfície
repair-picked = Selecionado
repair-picked-model = Modelo
repair-picked-faces = Faces
repair-picked-edges = Arestas abertas
repair-of-two = { $count } de 2
repair-nothing-picked = Nada selecionado.
repair-no-edge-near = Nenhuma aresta aberta perto do ponteiro: clique no contorno de um furo
repair-no-open-edges = Nenhuma aresta aberta: os modelos estão fechados, sem furo para ligar
repair-finding-edges = Procurando as arestas abertas
repair-clear-picks = Limpar
repair-flip-faces = Virar
repair-delete-faces = Excluir
repair-bridge = Ligar
repair-pick-faces-first = Selecione faces com o pincel primeiro.
repair-pick-two-edges = Selecione duas arestas abertas primeiro.
repair-editing = Alterando as faces
edit-flipped =
    { $count ->
        [one] { $count } face de { $name } virada
       *[other] { $count } faces de { $name } viradas
    }
edit-removed =
    { $count ->
        [one] { $count } face de { $name } removida
       *[other] { $count } faces de { $name } removidas
    }
edit-bridged =
    { $count ->
        [one] Arestas ligadas com { $count } face em { $name }
       *[other] Arestas ligadas com { $count } faces em { $name }
    }
edit-dropped-shells =
    { $count ->
        [one] { $count } casca de { $name } removida
       *[other] { $count } cascas de { $name } removidas
    }
edit-mended =
    { $count ->
        [one] { $count } alteração feita nas faces de { $name }
       *[other] { $count } alterações feitas nas faces de { $name }
    }
edit-no-such-face = { $name } não tem a face { $number }; as faces são numeradas a partir de 0
edit-no-such-shell = { $name } não tem a casca { $number }; as cascas são numeradas a partir de 1
edit-nothing-left = Isso é { $name } inteiro: removê-lo não deixaria nada
edit-bridge-not-open = Uma das arestas não está mais aberta, então não há o que ligar
edit-bridge-same = Uma aresta não pode ser ligada a si mesma
edit-bridge-in-line = As duas arestas estão sobre uma mesma linha, então nenhuma face as abrange
job-thread-stopped-edit = a tarefa que altera as faces parou sem terminar
repair-found = Encontrado
repair-found-note = O que a importação encontrou nos modelos com que a ferramenta trabalha: os selecionados ou todos os modelos na plataforma. Um clique em uma linha a marca nos modelos e leva a câmera ao primeiro deles, cada clique seguinte ao próximo, e o clique depois do último remove as marcas. As faces que se cruzam são contadas pela lupa, o que demora em um modelo grande.
repair-nothing-found = Nada para reparar.
repair-count-crossings = Contar faces que se cruzam
repair-nothing-on-plate = Nenhum modelo na plataforma.
repair-holes = Furos
repair-open-edges = Arestas abertas
repair-flat-faces = Faces sem área
repair-doubled-faces = Faces desenhadas duas vezes
repair-shells = Cascas
repair-crossing-faces = Faces que se cruzam
repair-uncounted = –
repair-counting = …
repair-method = Método
repair-method-repair = Reparar
repair-method-close-holes = Fechar furos
repair-method-close-small-holes = Fechar furos pequenos
repair-method-turn = Virar faces
repair-method-wrap = Envolver
repair-method-deep = Reparo profundo
repair-method-repair-note = Costura emendas, remove faces desenhadas duas vezes e resíduos que não envolvem nada, fecha todos os furos e vira os remendos para fora. Deixa o modelo como veio se isso deixasse mais problemas.
repair-method-close-holes-note = Fecha todos os furos e vira os remendos para fora, e nada mais.
repair-method-close-small-holes-note = Fecha apenas os furos deixados por uma face faltante e não vira nada.
repair-method-turn-note = Vira as faces orientadas para o lado errado para que todas as cascas fiquem voltadas para fora e não adiciona nada.
repair-method-wrap-note = Repara e depois envolve o modelo em uma única superfície externa: cascas sobrepostas são unidas exatamente, e uma parte totalmente dentro de outra se perde nela. Um interior oco mantém sua cavidade. Onde as cascas não podem ser unidas, como onde uma cruza a si mesma, mantém-se apenas o reparo.
repair-method-deep-note = Repara, envolve e repara de novo, para um modelo que os outros métodos deixam danificado. Como em “Envolver”, uma parte totalmente dentro de outra se perde nela.
repair-settings = Configurações
repair-settings-note = Um vértice afastado de uma aresta aberta dentro da tolerância de emenda é costurado a ela. Uma casca que não envolve nada, com área menor que o menor resíduo, é removida.
repair-seam-tolerance = Tolerância de emenda
repair-smallest-shell = Menor resíduo
repair-repair = Reparar
repair-repairing = Reparando

## panels/view_cube.rs

cube-top = Superior
cube-bottom = Inferior
cube-front = Frente
cube-back = Trás
cube-right = Direita
cube-left = Esquerda
# The button under the cube, and the action in the View menu, the key sheet and Find.
cube-home = Vista inicial

## panels/mask_pane.rs

mask-pick-machine = Selecione uma impressora para saber o painel em que desenhar as camadas.
mask-no-stack = Nenhuma pilha para mostrar ainda.
mask-pixels = { $width } × { $height } px
zoom-out = Diminuir o zoom
zoom-in = Aumentar o zoom
zoom-whole = Mostrar tudo ou clicar duas vezes
mask-cannot-draw = não foi possível desenhar a camada
mask-cannot-draw-full = não foi possível desenhar a camada por completo

## network/errands.rs

errand-pausing = Pausando
errand-resuming = Retomando
errand-stopping = Parando
errand-camera-on = Ligando a câmera
errand-camera-off = Desligando a câmera
errand-no-answer = a tarefa terminou sem resposta

## app.rs

app-cannot-build-preview = não foi possível criar a pré-visualização da camada

## job/hollow.rs

job-thread-stopped-hollowing = a tarefa de tornar oco parou sem terminar
hollow-no-room = a parede é espessa demais para deixar espaço para uma cavidade dentro do modelo
job-hollow-stopping = Parando…
# The model of a plate being hollowed, then the step it is in.
job-hollow-model-step = Modelo { $index } de { $total }: { $step }
job-step-preparing = Verificando o modelo
job-step-seeding = Medindo a superfície
job-step-carrying = Criando o campo
job-step-refining = Refinando o campo
job-step-surfacing = Criando a superfície
job-step-shaping = Finalizando
job-step-reading = Lendo os modelos
job-step-combining = Combinando-os
job-step-finishing = Criando o resultado
job-step-mending = Reparando a malha
job-step-crossing = Procurando onde ela cruza a si mesma
job-step-searching = Procurando a melhor forma de apoiá-lo
job-step-parting = Cortes feitos: { $done } de { $total }
job-step-surveying = Lendo a forma do modelo
job-step-painting = Pintando o modelo em partes
job-hollow-preparing = Verificando o modelo
job-hollow-seeding = Medindo a superfície
job-hollow-carrying = Atravessando a parede
job-hollow-refining = Moldando a parede
job-hollow-surfacing = Criando a superfície interna
job-hollow-shaping = Finalizando a casca

## job/import.rs

job-thread-stopped-import = a tarefa de importação parou sem terminar
import-stage-reading = Lendo
import-stage-repairing = Reparando
import-stage-surfacing = Gerando a superfície
import-stage-indexing = Indexando
import-stage = { $stage } { $name }

## job/measure.rs

# Both are megabytes: what measuring the plate takes in a browser, and what is left.
job-measure-short = Memória insuficiente para medir esta plataforma: precisa de cerca de { $needs } MB, { $free } MB livres
job-thread-stopped-measuring = a tarefa de medição parou sem terminar

## job/orient.rs

job-thread-stopped-orientation = a tarefa de orientação parou sem terminar
job-orient-none = a busca não encontrou nenhuma orientação

## job/place.rs

job-thread-stopped-support = a tarefa de suportes parou sem terminar
printer-printing-file = { $state }, { $file }, { $percent }%
job-cutting-plate = Cortando a plataforma…

## job/preview.rs

job-thread-stopped-preview = a tarefa de pré-visualização parou sem terminar

## job/relief.rs

job-thread-stopped-relief = a tarefa de relevo parou sem terminar
job-relief-no-texture = um modelo não tem textura para pressionar

## job/send.rs

job-thread-stopped-network = a tarefa de rede parou sem terminar
job-send-starting = Iniciando { $printer }
job-send-connecting = Conectando-se a { $printer }

## job/drains.rs

job-thread-stopped-drain-search = a tarefa de busca de furos de drenagem parou sem terminar

## job/trapped.rs

job-thread-stopped-drainage = a tarefa de drenagem parou sem terminar

## job/repair.rs

job-thread-stopped-repair = a tarefa de reparo parou sem terminar

## arrange.rs

# A placing the core refused (Arrange, Duplicate, Array, a printer change, an import).
placing-no-footprint = um modelo na plataforma não cobre nada que sirva para posicioná-lo
arrange-nothing = Nada visível na plataforma para organizar
# A placing the core refused, as above; the reason follows in English.
placing-failed = não foi possível posicionar os modelos: { $reason }
arrange-done = { $count } modelos organizados
arrange-cleared =
    { $count ->
        [one] { $count } modelo movido para fora do caminho
       *[other] { $count } modelos movidos para fora do caminho
    }
arrange-turned =
    { $count ->
        [one] { $count } modelo virado para caber na plataforma
       *[other] { $count } modelos virados para caber na plataforma
    }
arrange-short =
    { $count ->
        [one] Plataforma organizada; { $count } modelo não encontrou espaço
       *[other] Plataforma organizada; { $count } modelos não encontraram espaço
    }

## drain.rs

drain-nothing-visible = nada visível na plataforma para verificar
drain-found =
    { $count ->
        [0] Sem resina presa: tudo pode drenar
        [one] { $count } bolsão de resina presa
       *[other] { $count } bolsões de resina presa
    }

## drain/auto.rs

drain-auto-cancelled = Busca de furos de drenagem cancelada
drain-auto-drilled =
    { $count ->
        [0] Nenhum furo feito
        [one] { $count } furo feito
       *[other] { $count } furos feitos
    }
drain-auto-trapped = 
    { $count ->
        [one] { $count } bolsão não pôde ser drenado e continua vermelho.
       *[other] { $count } bolsões não puderam ser drenados e continuam vermelhos.
    }
drain-auto-moved = 
    { $count ->
        [one] { $count } modelo mudou durante a busca e não recebeu furos.
       *[other] { $count } modelos mudaram durante a busca e não receberam furos.
    }

## exchange.rs

exchange-cannot-import = não foi possível importar { $path }
exchange-imported = { $path } importado
exchange-choose-printer-file = escolha primeiro a impressora para a qual este arquivo foi fatiado
exchange-choose-printer-resin = escolha primeiro a impressora para a qual esta resina foi configurada

## export.rs

export-undrilled = Não foi possível cortar os furos de drenagem de { $model }, então ele foi exportado sem eles.
# The reason follows in English.
export-failed = não foi possível exportar os modelos: { $reason }
export-lost = a tarefa que gravava os modelos parou sem terminar
export-stopped = Exportação interrompida: nada foi gravado.
# The name, without extension, a file of several models is offered under.
export-plate-name = plataforma
filter-3mf = Modelo 3MF
filter-stl = Modelo STL

## panels/find.rs

find-group-tools = Ferramentas
find-group-actions = Ações
find-group-models = Modelos
find-move = mover
find-open = abrir
find-nothing = Nada tem esse nome

## panels/inspector/scope.rs

scope-keeping =
    { $count ->
        [one] { $count } modelo mantém números próprios.
       *[other] { $count } modelos mantêm números próprios.
    }

## panels/inspector/select.rs

select-selection = Seleção
select-on-plate = { $count } na plataforma
select-how = Clique em um modelo para selecioná-lo. Clique com Cmd para adicionar um à seleção e clique com Shift para selecionar tudo entre eles; todas as ferramentas passam a atuar sobre o que estiver selecionado.
select-how-touch = Toque em um modelo para selecioná-lo. Ative “Vários” acima do modelo e um toque adiciona um modelo à seleção ou o remove dela; todas as ferramentas passam a atuar sobre o que estiver selecionado.

## panels/plate_strip.rs

plates-gather = Mover a seleção para cá
# Puts every plate of the project on the printer and resin of the plate right-clicked.
plates-share-machine = Usar a impressora e a resina dela em todas as plataformas
plates-remove = Remover com o que está nela

## panels/printer_card/history.rs

history-none = Nenhuma impressão registrada.
history-read-again = Ler novamente
history-at-layer-of = na camada { $layer } de { $total }
history-at-layer = na camada { $layer }
history-finished = Concluída { $when }
history-stopped = Interrompida { $at }, { $when }
history-failed = Falhou { $at }, { $when }

## panels/printer_card/ring.rs

ring-printers = Impressoras na rede
ring-open = Abrir esta impressora

## panels/printer_card/sheet.rs

sheet-recent-prints = Impressões recentes
sheet-firmware = firmware { $version }

## panels/settings/machines/library.rs

library-all-brands = Todas as marcas
library-import = Importar um perfil
library-custom = Impressora personalizada
library-search = Buscar em todas as impressoras
library-machines =
    { $count ->
        [one] { $count } impressora
       *[other] { $count } impressoras
    }

## panels/stage.rs

stage-empty = Nada na plataforma
stage-empty-how = Solte um modelo na janela
stage-open = Abrir um modelo

## plate.rs

plate-select-printer = Selecionar uma impressora

## preview/job.rs

preview-nothing-visible = nada visível na plataforma para pré-visualizar
preview-cannot-cut = não foi possível cortar as camadas em pré-visualização

## relief.rs

relief-no-pixels = a imagem não tem pixels

## web/opfs.rs

web-no-storage = este navegador não tem armazenamento privado de arquivos

## job/reports.rs, in a browser

web-memory-ran-out = O navegador ficou sem memória, e o trabalho em andamento parou. Salve o projeto e recarregue a página antes de continuar.
web-thread-failed = Um erro no Encrust interrompeu o trabalho em andamento. Salve o projeto e recarregue a página antes de continuar.

## profiles.rs

picker-no-machine = Nenhuma impressora ainda. Adicione uma em “Impressora e resina”.
picker-no-resin = Ainda não há resinas nesta impressora. Adicione-as em “Impressora e resina”.
picker-your-machines = Suas impressoras
picker-machine-detail = { $maker } · .{ $extension }
picker-add-machine = Adicionar uma impressora
picker-on-machine = Em { $name }
picker-resin-detail = { $kind } · { $layer } µm
picker-add-resin = Adicionar uma resina

hint-click = Clique
hint-drag = Arraste
hint-shift = Shift
hint-esc = Esc
hint-modifier-click = clique com { $key }
hint-modifier-drag = arraste com { $key }
hint-clear = limpar
hint-remove = remover
hint-paint = pintar
hint-paint-shown = pintar o que aparece
hint-erase = apagar
hint-measure-two-points = em dois pontos
hint-measure-second-point = no segundo ponto
hint-measure-two-faces = em duas faces planas
hint-measure-second-face = na segunda face plana
hint-measure-freely = medir livremente
hint-drain-hole = no modelo para cortar um furo
hint-drain-channel = no modelo para adicionar um ponto ao canal
hint-relief-write = em um modelo para escrever nele
hint-pick-without-writing = selecionar sem escrever
hint-supports-pick = em uma parte de um suporte para selecioná-la
hint-supports-carry = para carregar o que estiver selecionado
hint-supports-level = para carregar nivelado pela plataforma
hint-supports-add = para adicionar ao que está selecionado
hint-supports-steps = uma alça em passos de 1 mm
hint-hollow-solid = no modelo para mantê-lo sólido ali
hint-hollow-rod = para traçar uma haste a partir do último bloqueador
hint-area-paint = onde os suportes devem ficar
hint-area-block = onde nenhum suporte pode ficar
hint-repair-faces = sobre as faces para selecioná-las
hint-repair-edge = em uma aresta aberta para selecioná-la
hint-let-go = soltar
hint-supports-place = no modelo para colocar um suporte
hint-supports-line = para traçar uma linha deles
hint-cut-part = na parte para marcá-la
hint-cut-through-point = no próximo ponto do plano
hint-cut-through-stop = para parar de selecionar pontos
hint-cut-parts-pick = em uma parte para selecioná-la
hint-cut-parts-choose = em uma linha de corte ou em uma parte para selecioná-la
hint-cut-parts-paint = para pintar com uma parte
hint-cut-parts-give = para passar as faces de uma parte às partes vizinhas
hint-gizmo-steps = uma alça em passos de 1 mm e 15°
hint-enter = Enter
hint-backspace = Backspace
hint-cut-line-first = no modelo para iniciar uma linha
hint-cut-line-next = no próximo ponto
hint-cut-line-freely = para colocar um ponto onde ele cair
hint-cut-line-insert = na linha para adicionar um ponto
hint-cut-line-move = em um ponto para movê-lo
hint-cut-line-remove = em um ponto para removê-lo
hint-cut-line-close = para fechar a linha
hint-cut-line-take-back = para remover o último ponto
hint-cut-spot-add = na emenda para adicionar uma fixação
hint-cut-spot-move = em uma fixação para movê-la
hint-cut-spot-remove = em uma fixação para removê-la
# Where fingers work the window: stands where `hint-click` does, before the same texts.
hint-tap = Toque
# Chips over the model, one or two short words each, as they share a phone's width. These stay on
# until tapped again and change what a tap or a drag does. A message naming one writes it as here.
touch-remove = Remover
touch-erase = Apagar
# The handles move in 1 mm and 15° steps.
touch-steps = Passos
# A tap adds to the selection.
touch-several = Vários
touch-rod = Haste
touch-line = Linha
# A dragged support is carried level, across the plate. Not the levelling of the printer.
touch-level = Nivelado
touch-freely = Sem ajuste
# A tap picks a model without writing text on it.
touch-pick = Só selecionar
# The brush gives a part's faces to the parts next to it.
touch-give = Passar
# The brush takes faces off the pick.
touch-let-go = Soltar
# A tap takes a whole surface.
touch-surface = Superfície
# From here on the chips act once: start again, stop picking points, close the line, remove its last point.
touch-clear = Limpar
touch-stop = Parar
touch-close-line = Fechar
touch-take-back = Voltar
# What a chip that stays on says while it is on: a whole sentence on a plate beside it.
touch-remove-blocker = Toque em um bloqueador para removê-lo.
touch-remove-hole = Toque em um furo para removê-lo.
touch-remove-support = Toque em um suporte para removê-lo.
touch-remove-point = Toque em um ponto para removê-lo.
touch-remove-fixing = Toque em uma fixação para removê-la.
touch-erase-said = Arraste sobre o que está pintado para apagar.
touch-steps-said = Arraste uma alça para mover em passos de 1 mm ou girar em passos de 15°.
touch-steps-supports = Arraste uma alça para mover o que está selecionado em passos de 1 mm.
touch-several-models = Toque em um modelo para adicioná-lo à seleção ou removê-lo dela.
touch-several-supports = Toque em uma parte de um suporte para adicioná-la ao que está selecionado ou removê-la dele.
touch-rod-said = Toque no modelo para traçar uma haste ali a partir do último bloqueador.
touch-line-said = Toque no modelo para colocar uma linha de suportes do último até ali.
touch-level-said = Arraste o que está selecionado para carregá-lo nivelado pela plataforma.
touch-freely-said = Toque para colocar o ponto exatamente ali, sem ajuste.
touch-pick-said = Toque em um modelo para selecioná-lo sem escrever nele.
touch-give-said = Arraste sobre uma parte para passar suas faces às partes vizinhas.
touch-let-go-said = Arraste sobre as faces selecionadas para soltá-las.
touch-whole-surface = Toque em uma superfície para selecioná-la inteira.

## panels/send_file.rs

send-file-not-sliced = { $file } não é um arquivo fatiado que o Encrust possa enviar

## chat_extension.rs

chat-extension-fetching = Baixando a extensão do cliente de chat…
chat-extension-opened = Extensão do cliente de chat aberta a partir de { $path }
# After the error, where the user can download it by hand.
chat-extension-failed = A extensão do cliente de chat não foi aberta; baixe-a de { $url }: { $error }
chat-extension-write = não foi possível gravar { $path }
chat-extension-open = não foi possível abrir { $path }
