# km-song-sync: tudo o que a página diz, em português do Brasil.
#
# Uma mensagem com `{ $variável }` é preenchida pelo Rust. Um template só nomeia mensagens sem
# nenhuma.

app-title = KaraokeMachine Song Sync
language-picker = Idioma
action-quit = Sair

home-heading = Adicionar letra a um arquivo MIDI
home-intro = Encontre o arquivo MIDI de uma música e clique em Selecionar. Depois cole a letra e clique em Iniciar. O editor de sincronização abre, e você toca em cada sílaba no ritmo da música. O editor salva um novo arquivo .kar ao lado da música. O arquivo original da música não é alterado.
home-no-machine = A máquina de karaokê não foi encontrada na mesma pasta deste programa, então o editor não pode ser iniciado. Instale a máquina de karaokê, ou informe onde ela está com --machine-exe.

words-label = Letra
words-placeholder = Digite um verso da música por linha. Deixe uma linha em branco entre as estrofes.
words-hint = Use um hífen para dividir uma palavra em sílabas: ka-ra-o-ke são quatro toques. Digite \- para um hífen que é cantado. Se esta caixa não estiver marcada, a música usa o arquivo de texto ao lado dela, ou a letra que ela já tem.
words-continue = Manter a parte da música que já está sincronizada, e sincronizar só o resto
words-use = Usar a letra desta caixa
words-selected = Música:
words-selected-none = Nenhuma música selecionada. Clique em Selecionar em uma música na primeira aba.
names-title = Título
names-artist = Artista
names-language = Idioma
names-language-none = Sem alteração
names-hint = Estes dados são salvos no arquivo sincronizado. Corrija os que estiverem errados na música. Deixe um campo vazio para manter o valor da própria música. Uma música sem título usa o nome do arquivo.
tab-song = 1. Escolher a música
tab-words = 2. Letra e início
column-file = Arquivo
column-title = Título
column-artist = Artista
column-words = Letra
action-clear = Limpar

action-start = Iniciar
action-select = Selecionar
action-reveal = Mostrar na pasta
action-go = Ir

browse-top-title = Ir para o início
browse-up-title = Subir uma pasta
browse-this-computer = Este computador
browse-folder-label = Caminho da pasta
browse-place-home = Pasta pessoal
browse-place-icloud = iCloud Drive
browse-named = Procurar
browse-part-of-a-name = Buscar por nome do arquivo, título ou artista
browse-nothing-found = Esta pasta não tem subpastas nem arquivos MIDI.
browse-nothing-called-that = Nenhum nome de arquivo, título ou artista desta pasta corresponde à busca.
browse-range = { $first } a { $last } de { $count }
page-previous = Anterior
page-next = Próxima

row-not-midi = O editor não consegue ler este arquivo.
row-uses-text-file = Usa a letra de { $file }.
row-own-words = Já tem letra.
row-output-exists = { $file } já existe.
words-replace = Substituir o arquivo sincronizado existente

editor-running = O editor está aberto com { $song }.
editor-running-hint = Pressione Ctrl+S no editor para salvar, e feche a janela dele quando terminar.
editor-saved = { $file } foi salvo.
editor-saved-nothing = O editor foi fechado sem salvar { $song }.
editor-failed = O editor não conseguiu abrir { $song }.

said-busy = O editor já está aberto. Feche-o antes de iniciar outra música.
said-no-song = Selecione um arquivo MIDI primeiro.
said-no-machine = A máquina de karaokê não foi encontrada, então o editor não pode ser iniciado.
said-no-words = Essa música não tem letra. Cole a letra na caixa e marque-a.
said-box-empty = A caixa da letra está vazia. Cole a letra, ou desmarque a caixa.
said-not-midi = O editor não consegue ler esse arquivo.
said-output-exists = Já existe um arquivo sincronizado. Para substituí-lo, marque primeiro a caixa de substituição.
said-reveal-failed = Não foi possível abrir a pasta.
