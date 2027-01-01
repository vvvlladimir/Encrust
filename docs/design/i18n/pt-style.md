# Portuguese: style

How `assets/i18n/pt.ftl` is written. The terms are in [`pt-glossary.md`](pt-glossary.md);
how a catalogue works is [`../i18n.md`](../i18n.md). The rules are in Portuguese, for
whoever translates.

## Tom e tratamento

- Público: donos de impressoras de resina, do iniciante ao experiente. Tom calmo e direto,
  sem burocracia («efetuar», «no âmbito de», «o referido»).
- Sem pronome de tratamento explícito; instruções no imperativo («Escolha a impressora»)
  ou infinitivo nos botões, descrições e estados em formas impessoais e ativas.
- «Por favor» é omitido. Sem culpar: «Não foi possível ler», não «Você escolheu o arquivo
  errado».
- O programa não fala de si na primeira pessoa: «Lendo as fontes…», não «Estou lendo».

## Formas das mensagens

| Tipo | Forma | Exemplo |
|---|---|---|
| Botão, item de menu | infinitivo | Salvar, Copiar, Tornar oco |
| Ferramenta, aba, seção | substantivo | Reparo, Medição, Suportes |
| Processo (progresso) | gerúndio | Fatiando, Gerando suportes |
| Estado depois da ação | o que aconteceu | Perfil de suportes salvo |
| Erro (minúscula, entra depois do contexto) | «não foi possível …» / o que está errado | não foi possível abrir { $path } |
| Confirmação | pergunta curta | Excluir? Redefinir todas as teclas? |
| Dica, descrição | frase completa com ponto | |

- Caixa de frase: maiúscula só na primeira palavra e em nomes próprios.
- Rótulos curtos, botões e títulos sem ponto final; erros em minúscula, como no inglês,
  porque a janela os cola depois de um contexto.
- Modelo e botão: «clique»; texto que serve para mouse e dedo: «toque» ou «clique».
  Modificadores: «clique com Shift» na frase, «Shift + clique» na lista de atalhos;
  nomes de teclas como no teclado (Ctrl, Shift, Esc).

## Pontuação e tipografia

- Aspas curvas “ ”: nomes de botões e campos no texto (Ative “Remover”), escritos como no
  rótulo, e nomes substituídos quando sem aspas a concordância quebra (Excluir “{ $name }”?).
- Reticências: um caractere «…», sem espaço antes.
- Travessão «—» com espaços; intervalo «0,3–1» com meia-risca sem espaços.
- Número e unidade separados por espaço inseparável (U+00A0): `{ $value } mm`.
  Grau e `{ $value }%` colados, como no inglês.
- Vírgula decimal só na prosa; números do programa chegam com ponto (`../i18n.md`).

## Substituições e números

- A concordância do trecho substituído se confere onde ele entra: `scope-*` entra como
  objeto («Fatia o modelo selecionado»).
- Contador sempre com `one`/`other`; quando a forma não importa, frase com dois-pontos:
  «faces sem área: { $count }».
- Nome de modelo de gênero desconhecido não concorda com o verbo: «Cortado: { $name }».

## Abreviações

Só as consagradas: h, min, s, mm, µm, ml, g, MB, N, MPa, «máx.», «mín.». Palavra que não
cabe troca por sinônimo mais curto, nunca é cortada no meio.
