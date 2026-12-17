# km-package-simple: every word its pages say, in Brazilian Portuguese.
#
# A message with a `{ $variable }` is filled in by the Rust. A template names only messages with
# none. A count carries a `[0]` variant, because Portuguese files zero under `one`.

app-title = KaraokeMachine Simple Package Builder
language-picker = Idioma
action-quit = Sair

home-heading = Criar um pacote a partir de uma pasta
home-intro = Escolha uma pasta de arquivos de karaokê. Cada arquivo MIDI, vídeo, par MP3+G e música UltraStar dentro dela e das subpastas vira uma música do pacote. Você pode renomear músicas e deixar algumas de fora antes de criar o pacote.
home-uncurated = Os pacotes criados aqui são marcados como sem curadoria, porque ninguém revisou as músicas. A marca aparece nas listas de pacotes da máquina, mas não na televisão.
home-folder = Pasta
home-folder-placeholder = O caminho completo de uma pasta
action-read = Analisar pasta
action-other-folder = Escolher outra pasta

action-browse = Procurar
action-use-folder = Usar esta pasta
action-close-browser = Fechar
browse-top-title = Ir para o topo
browse-up-title = Subir uma pasta
browse-this-computer = Este computador
browse-place-home = Pasta pessoal
browse-place-icloud = iCloud Drive
browse-folders-named = Filtrar por nome
browse-part-of-a-name = Parte do nome da pasta
browse-nothing-found = Não há pastas aqui.
browse-no-folder-called-that = Nenhuma pasta aqui corresponde a esse nome.
browse-range = Pastas { $first } a { $last } de { $count }

said-failed = Algo deu errado:
said-busy = Espere a tarefa atual terminar.
said-canceled = A criação foi cancelada. Os pacotes já concluídos continuam na pasta de destino.
said-no-folder = Essa pasta não existe.
said-nothing-kept = Mantenha pelo menos uma música.
said-no-name = Digite um nome para o pacote.
said-reveal-failed = Não foi possível abrir a pasta.
said-linked-base-missing = A pasta onde os caminhos vinculados começam não existe.
said-linked-base-outside = Os caminhos devem começar na pasta que você escolheu ou em uma pasta acima dela.
said-linked-base-name = Uma pasta entre as duas tem um nome que não pode ser usado em um caminho vinculado.

progress-reading = Lendo a pasta: { $done } de { $total } arquivos MIDI.
progress-building = Gravando o pacote { $volume } de { $volumes }: música { $done } de { $total }.
progress-stopping = Parando depois da música atual.

form-uncurated = O pacote é marcado como sem curadoria.
form-name = Nome
form-version = Versão
form-publisher = Editor
form-language = Idioma padrão das músicas
form-out = Salvar na pasta
form-language-hint = Usado para as músicas cujos arquivos não indicam o idioma. Escolha Indeterminado se você não souber.
form-advanced = Avançado
form-linked = Criar pacotes vinculados, que não contêm arquivos de música
form-linked-hint = Um pacote vinculado indica cada música pelo caminho dela abaixo da pasta onde os caminhos começam. Ele só toca em uma máquina que permite pacotes vinculados, a partir dessa pasta ou de uma cópia dela. Uma música dentro de um zip fica de fora.
form-linked-base = Os caminhos vinculados começam em
form-loudness = Medir o volume de cada música
form-loudness-hint = A máquina usa essa medida para tocar vídeos e músicas MP3+G no mesmo volume das outras músicas. A medição lê cada música do início ao fim, o que ocupa a maior parte do tempo de criação. Músicas criadas sem a medição tocam no volume original.
form-write-spec = Salvar também a descrição de cada pacote
form-write-spec-hint = A descrição é um arquivo .kmspec.yaml salvo ao lado do pacote. Ela lista as músicas do pacote, e o km-pack build pode usá-la para criar o pacote de novo. Ela é salva mesmo se a criação falhar.
linked-path-example = Caminho da primeira música, dentro da pasta de pacotes vinculados da máquina:
linked-path-machine = Na máquina, configure a pasta de pacotes vinculados como { $folder } ou uma cópia dela.
action-build = Criar

songs-summary = { $count ->
    [0] { $kept } de { $count } músicas entram
    [one] { $kept } de { $count } música entra
   *[other] { $kept } de { $count } músicas entram
  }, em { $volumes ->
    [0] { $volumes } pacotes.
    [one] { $volumes } pacote.
   *[other] { $volumes } pacotes.
  }
songs-range = Músicas { $first } a { $last } de { $count }
songs-shift-hint = Clique numa caixa com Shift para manter ou deixar de fora todas as músicas entre ela e a última caixa clicada.
column-number = Número
column-kind = Tipo
column-title = Título
column-artist = Artista
column-language = Idioma
column-suitability = Adequação
column-keep = Manter
action-leave-out-low = Deixar de fora todas as músicas com adequação abaixo de { $threshold }
page-previous = Anterior
page-next = Próxima

kind-midi = MIDI
kind-video = Vídeo
kind-cdg = MP3+G
kind-ultrastar = UltraStar
kind-lrc = LRC

left-heading = { $count ->
    [0] { $count } arquivos não são músicas
    [one] { $count } arquivo não é música
   *[other] { $count } arquivos não são músicas
  }
left-unreadable = não pôde ser lido.
left-not-midi = não é um arquivo MIDI que este programa consiga ler.
left-copy = é uma cópia de { $detail }.
left-ultrastar = é um arquivo UltraStar que este programa não consegue usar: { $detail }
left-lrc = é um arquivo LRC que este programa não consegue usar: { $detail }
left-no-graphics = não tem um arquivo .cdg correspondente, então não tem letra.
left-no-audio = não tem um arquivo de áudio correspondente, então não tem música.
left-other = ficou de fora: { $detail }

built-heading = { $count ->
    [0] { $count } pacotes gravados.
    [one] { $count } pacote gravado.
   *[other] { $count } pacotes gravados.
  }
built-uncurated = Cada um é marcado como sem curadoria.
built-linked = Cada um é um pacote vinculado, que não contém arquivos de música, então a máquina também precisa da pasta de músicas.
built-listing = Cada pacote tem uma lista das suas músicas ao lado, em um arquivo .txt com o mesmo nome.
built-spec = A descrição de cada pacote está salva ao lado dele:
built-skipped = { $count ->
    [0] { $count } músicas não entraram
    [one] { $count } música não entrou
   *[other] { $count } músicas não entraram
  }
count-songs = { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
  }
action-reveal = Mostrar na pasta
action-back = Voltar às músicas
action-cancel = Cancelar
