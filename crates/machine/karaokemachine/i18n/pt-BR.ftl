# O que o editor de sincronia de letras diz na própria tela. Veja `src/sync.rs`.
#
# Os nomes das teclas (Space, Ctrl+S) ficam no código, pois são o que está impresso nelas.

## A janela e a linha no topo

sync-window-title = Sincronia de letra - { $title }
sync-mode-tapping = MARCANDO
sync-mode-review = REVISÃO
sync-playing = Tocando
sync-paused = Pausado
sync-status = { $transport }   { $position } / { $length }   andamento { $tempo }%   { $tapped } de { $total } marcadas
sync-status-unsaved = { $status }   não salvo
sync-channel = canal { $number }
sync-channel-named = canal { $number } ({ $name })
sync-vocal-label = Linha vocal: { $channel }
sync-vocal-label-silenced = Linha vocal: { $channel }, sem som
sync-vocal-label-detecting = Linha vocal: detectando pelas suas marcações
sync-vocal-label-not-found = Linha vocal: não encontrada. Aperte M para escolher uma
sync-vocal-label-no-channel = Linha vocal: este arquivo não tem canal melódico
# A palavra selecionada dentro da linha, e onde ela começa.
sync-selected-at = { $line }   em { $time }

## Mensagens

sync-start = Aperte Enter para tocar a música, depois aperte Space em cada palavra
# O editor foi aberto nas palavras do próprio arquivo, e num arquivo para continuar marcando.
sync-reopened = Mostrando as palavras do arquivo com o tempo atual. Mova as palavras que precisar, depois aperte Ctrl+S para salvar
sync-continued = { $tapped } palavras já têm tempo marcado. Aperte Enter para tocar a partir da próxima palavra
sync-unsaved-close = Não salvo. Aperte Ctrl+S para salvar, ou feche de novo para sair sem salvar
sync-unsaved-esc = Não salvo. Aperte Ctrl+S para salvar, ou Esc de novo para sair sem salvar
sync-saved = { $tapped } de { $total } palavras salvas em { $file }
sync-not-saved = Não salvo: { $reason }
sync-words-saved = As palavras foram salvas como texto em { $file }
sync-words-exist = { $file } já existe, então as palavras não foram salvas
sync-nothing-to-review = Nenhuma palavra foi marcada ainda, então não há o que revisar
sync-tapping-again = Marcação retomada a partir da próxima palavra
sync-cleared = Todas as marcações foram apagadas. Aperte Enter para tocar, ou Ctrl+Shift+Backspace de novo para recuperá-las
sync-clear-undone = Marcações recuperadas
sync-review-so-far = Revisando as { $tapped } palavras marcadas até agora. Aperte R para voltar a marcar
sync-all-tapped = Todas as palavras estão marcadas. Aperte R para revisar, ou Backspace para desfazer a última marcação
sync-review-all = Revisando. A música toca de novo com o seu tempo para você conferir. Aperte R para voltar a marcar
sync-all-tapped-no-vocal = Todas as palavras estão marcadas, mas as suas marcações não correspondem a nenhum canal. Aperte M para escolher a linha vocal
sync-paused-tap = A música está pausada. Aperte Enter para tocar
sync-word-ends = "{ $word }" termina aqui
sync-end-refused = E só termina uma palavra depois que ela começa, com a música tocando
sync-vocal-is = A linha vocal é o { $channel }. Aperte V para tirar o som dele e ouvir o resto
sync-vocal-is-silenced = A linha vocal é o { $channel }, e está sem som
sync-no-vocal = Nenhuma linha vocal selecionada. Aperte M para escolher um canal
sync-silenced = O { $channel } está sem som. Aperte V para ativar o som
sync-sounds-again = O som do { $channel } foi ativado
sync-taps-follow = Suas marcações correspondem ao { $channel }, então ele agora é a linha vocal. Aperte M para mudar
sync-snapped = { $moved } palavras movidas para as notas do { $channel }. Aperte Ctrl+Z para desfazer
sync-snap-undone = As palavras voltaram para onde você marcou
sync-no-audio = Sem saída de áudio. Tentando de novo
sync-audio-back = Saída de áudio restaurada

## A lista de teclas: sobre o que as teclas da linha agem, depois o que cada uma faz

sync-row-tap = MARCAR
sync-row-word = PALAVRA
sync-row-song = MÚSICA
sync-row-notes = NOTAS
sync-row-file = ARQUIVO
sync-key-next-word = próxima palavra
sync-key-end-word = terminar a palavra
sync-key-undo = desfazer
sync-key-tap-line-again = marcar esta linha de novo
sync-key-play-pause = tocar / pausar
sync-key-seek = 5 s
sync-key-tempo = mais lento / mais rápido
sync-key-vocal-next = próximo canal como linha vocal (Shift: anterior)
sync-key-silence = tirar o som
sync-key-save = salvar
sync-key-save-words = salvar as palavras em um arquivo .txt, se não houver um
sync-key-leave = sair
sync-key-hide-keys = esconder estas teclas
sync-key-show-keys = mostrar teclas
sync-key-review-so-far = revisar o que já foi marcado
sync-key-back-to-tapping = voltar a marcar
sync-key-clear = apagar todas as marcações
sync-key-select = selecionar
sync-key-select-sung = selecionar a palavra cantada
sync-key-end-here = terminar aqui
sync-key-move = mover 10 ms (Shift 50)
sync-key-play-line = tocar esta linha
sync-key-snap = mover as palavras para as notas da linha vocal (Ctrl+Z para desfazer)
