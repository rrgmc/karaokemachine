# O que as páginas de `/admin/` dizem.
#
# Tradução de `en.ftl`, que é onde toda mensagem é escrita primeiro.
#
# **Um leitor diferente do cantor.** Aqui é quem instalou a máquina, sentado na frente dela de
# propósito — então uma frase pode explicar uma consequência, o que um aviso num celular não pode.

## As páginas

admin-title = Configurando a máquina de karaokê
tab-machine = Esta máquina
tab-songs = Músicas
tab-sound = Som
tab-pictures = Imagens

## Os painéis de Esta máquina

pane-general = Geral
pane-access = Acesso
pane-singers = Cantores e fila
pane-playback = Reprodução
pane-developer = Desenvolvedor
pane-singers-none = Esta máquina não tem ajustes de cantores.

## Entrar

sign-in = Entrar
password-field = Senha
password-placeholder = pelo menos 4 caracteres

## Este programa entrando na máquina

login-yes = Este programa está conectado.
login-no = Este programa não está conectado, então nada aqui pode ser alterado ainda.
login-needed = Digite a senha desta máquina para fazer alterações.
login-forgotten = A senha salva foi removida deste computador.

## A máquina

machine-name = Nome da máquina
machine-where = Endereço
machine-unreachable = Não foi possível acessar a máquina.
machine-open-hint = { $addresses ->
    [0] Abra um destes num celular para procurar e escolher músicas.
    [one] Abra este endereço num celular para procurar e escolher músicas.
   *[other] Abra um destes num celular para procurar e escolher músicas.
 }
password-change = Trocar
password-change-warning = Ao trocar a senha, todos os navegadores são desconectados, inclusive este.

## Músicas

songs-add = Adicionar músicas
songs-empty = Nenhuma música ainda. Adicione um pacote acima.
column-package = Pacote
column-songs = Músicas
column-numbers = Números
column-bank = Banco
column-move = Mover
package-bank = Banco de sons de { $package }
package-remove = Remover { $package }

## Som

bank-add = Adicionar um banco de sons
bank-add-hint = Um SoundFont define o som dos instrumentos. Um arquivo .sf2, de até 1 GB.
recommended-bank-heading = Banco de sons recomendado
recommended-bank-offer = { $bank } ({ $size } MB) soa melhor que o que vem com o app.
recommended-bank-license = Licença: { $license }
recommended-bank-download = Baixar e usar
recommended-bank-not-now = Agora não
recommended-bank-working = Baixando { $bank }: { $percent }%. Recarregue esta página para ver o andamento.
recommended-bank-started = O download começou. A máquina usa o banco de sons quando ele termina.
recommended-bank-declined = A máquina não pergunta mais sobre o banco de sons. Você pode baixar aqui quando quiser.
banks-here = Bancos de sons nesta máquina
bank-use = Usar este
bank-bundled = incluído
bank-playing = tocando
bank-remove = Remover { $bank }
column-file = Arquivo
column-size = Tamanho
package-flag-uncurated = sem curadoria
package-flag-linked = vinculado
package-reads-from = Toca de { $folder }
package-reads-from-all = Toca de qualquer lugar da pasta vinculada
column-version = Versão
output-heading = Saída de áudio
output-hint = Esta configuração fica salva.
output-system = Padrão do sistema
output-choose = Escolha uma saída
output-save = Usar esta saída
output-playing = Tocando por { $device }.
output-is-system = padrão atual do sistema
output-absent = não conectada
output-changed = O som agora sai por { $device }.
output-changed-system = O som agora sai pela saída padrão do sistema.
output-fell-back = A saída escolhida não foi encontrada, então o som está saindo por “{ $device }”.
output-show-all = Mostrar todos os nomes de cada saída
output-show-fewer = Mostrar uma linha por saída
output-busy = Não é possível trocar a saída enquanto uma música está tocando ou na fila. Pare a música primeiro.
output-none = Esta máquina não informou nenhuma saída de áudio.
level-heading = Nível de saída
level-hint = Ajuste uma vez e depois use o controle de volume do amplificador. O nível máximo costuma ser o melhor.
level-now = Nível de saída: { $db } dB.
level-decibels = { $db } dB
level-save = Usar este nível
level-change = Mudar o nível
level-hide = Manter o nível atual
level-changed = Nível de saída ajustado para { $db } dB.
level-deeper = O nível atual está abaixo do alcance do controle deslizante.
level-none = Esta saída não tem nível ajustável. Use o controle de volume do aparelho ligado a ela.
level-unreadable = Não foi possível ler esse nível.
level-confirm-from = Agora
level-confirm-to = Depois
confirm-level-heading = Aumentar o nível de saída?
confirm-level = Este é o nível enviado ao amplificador, então tudo vai ficar mais alto na mesma medida. Se o volume do amplificador já estiver ajustado, abaixe-o antes.
confirm-level-button = Aumentar o nível
lyric-offset-heading = Sincronia da letra
lyric-offset-hint = Se a letra for destacada depois da música nesta TV, adiante-a. Esta configuração fica salva.
lyric-offset-none = A letra é destacada junto com a música.
lyric-offset-early = A letra é destacada { $ms } ms antes da música.
lyric-offset-late = A letra é destacada { $ms } ms depois da música.
lyric-offset-save = Usar este tempo
lyric-offset-unreadable = Não foi possível ler esse tempo.

## Imagens

picture-add = Adicionar um pacote de imagens
picture-next = Próxima
picture-changes-every = Muda a cada
picture-interval = { $seconds ->
    [0] { $seconds } segundos
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
 }
picture-interval-and-song = { $interval }, e quando uma música começa
picture-in-folder = Na pasta
picture-remove = Remover { $picture }

## Ações

action-add = Adicionar
upload-sending = Enviando. Mantenha esta página aberta até terminar.
action-remove = Remover
action-rename = Renomear
action-cancel = Cancelar
action-on-screen = Na tela
action-on-machine = Nesta máquina

## Idioma

locale-machine = Idioma da tela

machine-elsewhere = Outra máquina

pictures-find-heading = Procurar na internet
pictures-find-hint = Procure fotos, confira se a letra fica legível sobre elas e monte um pacote para enviar à máquina.
pictures-find-link = Procurar imagens
banks-fetch-heading = Baixar da internet
banks-fetch-hint = Baixe um banco de sons e envie para uma máquina que não tem conexão com a internet.
banks-fetch-link = Baixar um banco de sons
locale-save = Salvar
locale-changed = A tela agora está neste idioma.
no-such-locale = Esse idioma não está disponível nesta versão.

## Modo demonstração

demo-heading = Modo demonstração
demo-hint = Toca músicas automaticamente quando ninguém está cantando.
demo-enabled = Modo demonstração
demo-persist = Manter depois de reiniciar
demo-save = Salvar
demo-on-run = Modo demonstração habilitado até reiniciar.
demo-on-stored = Modo demonstração habilitado, inclusive depois de reiniciar.
demo-off-run = Modo demonstração desabilitado até reiniciar.
demo-off-stored = Modo demonstração desabilitado, inclusive depois de reiniciar.
demo-delay-label = Começar depois de tantos segundos sem uso
demo-delay-save = Salvar
demo-delay-saved = O modo demonstração vai começar depois de { $seconds } segundos sem uso. Esta configuração é mantida depois de reiniciar.
demo-delay-bad = Digite um número de segundos.

## O fim de uma música

end-on-silence-hint = Alguns arquivos continuam em silêncio depois que a música acaba.
end-on-silence-enabled = Pular o silêncio no fim da música
end-on-silence-on = A máquina passa para a próxima música assim que a música acaba.
end-on-silence-off = A máquina toca cada música até o fim do arquivo, com o silêncio.

## Tom e ritmo das músicas gravadas

adjust-recordings-hint = Vale para vídeos, MP3+G e outras músicas gravadas. Desligue se a reprodução travar.
adjust-recordings-enabled = Permitir mudar o tom e o ritmo de músicas gravadas
adjust-recordings-on = As mudanças de tom e ritmo valem para as músicas gravadas, a partir da próxima música.
adjust-recordings-off = As músicas gravadas tocam no tom e no ritmo originais, a partir da próxima música.

## O anúncio

announcement-heading = Anúncio
announcement-hint = Mostra o título e o cantor antes de uma música da fila começar.
announcement-enabled = Anunciar cada música
announcement-length-label = Segundos na tela
announcement-save = Salvar
announcement-on = Cada música da fila é anunciada por { $seconds } segundos.
announcement-off = As músicas da fila começam sem anúncio.
announcement-length-bad = Digite um número de segundos.

window-menu-heading = Menu na tela
window-menu-hint = Um botão Menu aparece quando o mouse passa sobre a janela.
window-menu-on = O botão Menu aparece quando o mouse passa sobre a janela.
window-menu-off = O botão Menu fica oculto.

display-panels-heading = Painéis na tela
display-panels-hint = Mostra os controles de busca, fila e reprodução na tela da própria máquina. Desligue se os convidados tiverem acesso a ela.
display-panels-on = Os painéis interativos aparecem na tela.
display-panels-off = Os painéis interativos estão desligados.

updates-heading = Atualizações
updates-hint = Consulta um arquivo pequeno na página de versões. Nada é instalado.
updates-found = A versão { $version } está disponível.
updates-download = Baixar { $name }
updates-release-page = Novidades e todos os downloads
updates-skip = Pular esta versão
updates-checking = Verificando agora. Recarregue daqui a pouco.
updates-failed = Não foi possível acessar a página de versões. Verifique a rede e tente de novo.
updates-current = Esta é a versão mais nova.
updates-checked-on = Última verificação em { $date }.
updates-check-now = Verificar agora
updates-automatic = Verificar uma vez por dia
updates-declined = A verificação automática está desligada nesta sessão. Você ainda pode usar Verificar agora.
updates-check-started = Procurando uma versão mais nova. Recarregue daqui a pouco.
updates-automatic-on = As atualizações são verificadas uma vez por dia.
updates-automatic-off = As atualizações só são verificadas quando você aperta Verificar agora.
updates-skipped = A versão { $version } não será mais oferecida. Versões mais novas continuarão sendo oferecidas.

## Desligar

power-heading = Energia
power-restart = Reiniciar o aplicativo
power-restart-hint = Aplica as configurações que precisam de reinicialização.
power-shutdown = Desligar a máquina
power-shutdown-hint = Faça isso antes de tirar da tomada.

confirm-shutdown-heading = Desligar esta máquina?
confirm-shutdown = A máquina vai desligar. Alguém vai precisar apertar o botão de energia para ligá-la de novo.
confirm-shutdown-button = Desligar

farewell-restart-heading = Reiniciando
farewell-restart = A máquina está reiniciando. Esta página vai recarregar sozinha em alguns segundos.
farewell-shutdown-heading = Desligando
farewell-shutdown = A máquina está desligando. Aperte o botão de energia para ligá-la de novo.

## Confirmar uma remoção

confirm-remove-heading = Remover “{ $name }”?
confirm-remove-button = Remover
confirm-remove-package = { $songs ->
    [0] As { $songs } músicas dele são removidas
    [one] A única música dele é removida
   *[other] As { $songs } músicas dele são removidas
 } desta máquina, e o arquivo do pacote é apagado.
confirm-remove-bank = O arquivo do banco é apagado desta máquina.
confirm-remove-bank-playing = Este banco de sons está em uso. O banco de sons incluído será usado no lugar dele.
confirm-remove-picture = O arquivo da imagem é apagado desta máquina.

## O que uma página diz quando não acha o que a URL nomeou

no-such-package = Pacote não encontrado.
no-such-bank = Banco de sons não encontrado.
no-such-picture = Imagem não encontrada.
confirm-remove-picture-last = Esta é a última imagem personalizada. As imagens padrão serão exibidas no lugar.
pictures-in-it = Imagens neste pacote

## O texto corrido das páginas

password-new = Nova senha
machine-name-hint = Celulares e ferramentas mostram este nome.
pictures-bundled-hint = Imagens padrão. As suas substituem estas.
picture-kinds-hint = Um arquivo .zip com imagens JPEG, PNG ou WebP.
picture-showing-nothing = nenhuma ainda
songs-add-hint = Um pacote é um arquivo único que contém as músicas com os números, os títulos e os artistas. Crie um com o Package Builder e envie para cá.
songs-count = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 } em { $packages ->
    [0] { $packages } pacotes
    [one] { $packages } pacote
   *[other] { $packages } pacotes
 }.
page-title = { $machine } — configuração

## A aba Problemas

tab-problems = Problemas
problems-refused-heading = Pacotes que não carregaram
problems-refused-hint = Estes arquivos de pacote estão nesta máquina, mas as músicas deles não puderam ser carregadas.
problems-refused-empty = Todos os pacotes foram carregados.
problems-other-heading = Outros problemas
problems-other-empty = O som e as imagens estão funcionando.
column-what-is-wrong = Problema
problems-delete = Apagar o arquivo
problems-delete-label = Apagar { $file }
problems-go-there = Abrir a aba para ver os detalhes
problems-choose-bank = Escolha um banco de sons
confirm-delete-heading = Apagar “{ $file }”?
confirm-delete-button = Apagar o arquivo
problems-nothing-refusing = Este problema foi resolvido. Ele foi corrigido, ou o arquivo foi removido.
problems-file-gone = O arquivo não existe mais.

## De onde vêm as imagens na tela

pictures-from-owner = Suas próprias imagens.
pictures-from-overlay = Imagens locais.
pictures-from-bundled = Imagens padrão.
column-folder = Pasta
confirm-delete-problem = O arquivo é apagado desta máquina.
confirm-delete-problem-rebuild = Se puder, gere este pacote de novo e envie outra vez. Isso resolve o problema em vez de só remover o arquivo.
pictures-from-setting = As imagens vêm da pasta definida por wallpaper.dir em settings.json, que tem prioridade. As imagens adicionadas aqui só vão aparecer depois que essa configuração for removida.
factory-password-banner = Esta máquina ainda usa a senha padrão.
factory-password-change = Trocar
factory-password-explained = Este PIN foi criado quando a máquina ligou pela primeira vez. Ele aparece na tela da máquina até você trocá-lo.
password-reset = Gerar um novo PIN
sessions-heading = Aparelhos conectados
sessions-explained = Desconecta todos os celulares e navegadores, inclusive este. A senha não muda.
sessions-reset = Sair em todos os aparelhos
access-heading = Permissões
access-explained = O que um celular sem código pode fazer. A senha de administrador permite tudo.
access-room = Sem código
access-view = Só visualizar
access-request = Pedir músicas
access-queue = Pedir músicas, adicionar fora da vez, mudar tom e ritmo
access-control = Tudo acima, mais pular e tocar agora
singers-heading = Cantores
singers-queue-order = Ordem da fila
singers-order-arrival = Na ordem dos pedidos
singers-order-turns = Os cantores se revezam
singers-name-required = Exigir o nome do cantor
singers-max-per-device = Cantores por celular
singers-max-waiting = Músicas em espera por cantor
singers-save = Salvar
singers-saved = Configurações de cantores salvas.
keep-evening-heading = Depois de reiniciar
keep-evening-hint = Mantém a noite depois de uma queda de energia. Nada toca até alguém apertar Tocar.
keep-evening-enabled = Manter a fila e os cantores
keep-evening-on = A fila e os cantores são mantidos depois de reiniciar.
keep-evening-off = A fila começa vazia a cada reinicialização.
linked-packages-heading = Pacotes vinculados
linked-packages-hint = Um pacote vinculado não contém arquivos de música. Ele os toca de uma pasta desta máquina. Só permita pacotes vinculados que você mesmo montou ou que recebeu de alguém de confiança.
linked-packages-folder = Pasta dos pacotes vinculados
linked-packages-folder-hint = O caminho completo da pasta nesta máquina, por exemplo /tunes/karaoke ou D:\tunes\karaoke. Deixe em branco para não usar uma pasta.
linked-packages-folder-save = Salvar a pasta
linked-packages-folder-saved = Os pacotes vinculados vão tocar desta pasta.
linked-packages-folder-saved-missing = Salvo, mas esta pasta não existe. Os pacotes vinculados só vão funcionar quando ela existir.
linked-packages-folder-cleared = A pasta foi removida. Os pacotes vinculados não funcionam sem uma.
linked-packages-folder-unset = Nenhuma pasta foi definida, então os pacotes vinculados ainda não funcionam.
linked-packages-folder-missing = A pasta não existe, então os pacotes vinculados ainda não funcionam.
linked-packages-enabled = Permitir pacotes vinculados
linked-packages-on = Pacotes vinculados permitidos.
linked-packages-on-no-folder = Salvo. Os pacotes vinculados só vão funcionar depois que você definir uma pasta.
linked-packages-on-folder-missing = Salvo. Os pacotes vinculados só vão funcionar quando a pasta existir.
linked-packages-off = Pacotes vinculados não permitidos. As músicas de pacotes vinculados já adicionados são removidas quando nada estiver tocando.
singers-number-bad = Digite um número inteiro, ou deixe a primeira caixa vazia.
access-queue-code = Código para adicionar músicas fora da vez
access-control-code = Código para pular e tocar agora, além de adicionar fora da vez
access-host-code = Código para a aba do anfitrião
access-code-set = definido
access-code-unset = não definido
access-code-clear = Limpar
access-save = Salvar
debug-heading = Depuração
debug-explained = Toca arquivos direto do disco da máquina. Vale a partir da próxima reinicialização.
switch-after-restart = Vale a partir da próxima reinicialização.
console-heading = Console de desenvolvimento
console-explained = Uma página em /dev/ que não pede senha enquanto está ligada. A depuração também precisa estar ligada. Vale a partir da próxima reinicialização.
console-needs-debugging = O console está ligado, mas a depuração está desligada. Ligue os dois para usar o console.
performance-heading = Estatísticas de quadros
performance-explained = Desenha as estatísticas de quadros sobre a imagem, como a tecla F12.
songs-uncounted = não foi possível contar

error-offline = Esta máquina não está respondendo.
error-unauthorized = Esta máquina pede uma senha.
error-not-found = Não encontrado.

tab-library = Biblioteca
action-in-library = Nesta biblioteca
library-what = Esta biblioteca
library-name = Nome da biblioteca
library-packages = Pacotes
library-wallpaper-packs = Pacotes de papéis de parede
library-unreadable = Não foi possível ler os dados da biblioteca.
library-no-address = Ainda não está na rede.
library-address-hint = As máquinas encontram esta biblioteca automaticamente. Se pedirem um endereço, digite um destes.
library-pin = PIN de administração
library-pin-hint = Use como senha até definir a sua. Também é gravado no log da biblioteca toda vez que ela inicia.
library-password-warning = Desconecta todos os navegadores e ferramentas, inclusive este. As máquinas continuam lendo da biblioteca.
library-name-hint = As máquinas mostram este nome ao oferecer a biblioteca.
autostart-heading = Iniciar quando eu entrar
autostart-hint = Inicia como um ícone na bandeja do sistema ou na barra de menus, sem janela, para as máquinas a encontrarem.
autostart-enabled = Iniciar a biblioteca quando eu entrar
autostart-on = A biblioteca inicia quando você entra.
autostart-off = A biblioteca não inicia mais quando você entra.
autostart-needs-approval = Permita o KaraokeMachine Library nos Ajustes do Sistema, Geral, Itens de Início.
read-password-heading = Acesso de leitura
read-password-is-open = Qualquer um na rede pode ler
read-password-is-set = A leitura exige senha
read-password-hint = Instalar e remover sempre exigem a senha de administrador acima. Uma máquina pede esta senha quando se conecta a esta biblioteca.
read-password-save = Definir a senha de leitura
read-password-clear = Remover a senha de leitura
read-password-set = A leitura agora exige a senha.
read-password-cleared = Qualquer um na rede pode ler de novo.
read-password-too-short = A senha precisa ter pelo menos { $min } caracteres.
source-heading = De onde vêm as músicas
source-now = Agora
source-next = Depois da próxima reinicialização
source-library = A biblioteca de músicas
source-local = As músicas desta máquina
source-address = Endereço
source-pending = A mudança vale depois da próxima reinicialização. Até lá, as músicas e a fila atuais continuam como estão. Cada origem guarda a própria fila, que volta quando você trocar de volta para ela.
source-choose = Escolher uma biblioteca de músicas
source-use-local = Usar as músicas desta máquina
source-page-hint = Uma biblioteca de músicas guarda os seus pacotes em um computador, e toda máquina que a usa mostra as mesmas músicas com os mesmos números. Os pacotes, o catálogo e os bancos de sons desta máquina não mudam, então voltar para eles restaura exatamente o que ela tinha.
source-password-heading = Esta biblioteca pede a senha de leitura
source-password-hint = A máquina entra uma vez e guarda só o acesso que a biblioteca concede. A senha em si não é salva.
source-password = Senha de leitura
source-sign-in = Entrar e usar esta biblioteca
source-found = Encontradas na rede
source-found-none = Nenhuma biblioteca de músicas respondeu na rede. Digite o endereço dela abaixo.
source-found-off = A descoberta na rede está desligada nesta máquina. Digite o endereço da biblioteca abaixo.
source-in-use = em uso
source-use = Usar esta biblioteca
source-address-heading = Pelo endereço
source-address-hint = A janela da biblioteca mostra os endereços dela. Se você não informar a porta, a porta padrão da biblioteca é usada.
source-back = Voltar para Músicas
source-blank-address = Digite o endereço da biblioteca.
source-chosen = Depois da próxima reinicialização, esta máquina vai usar as músicas de { $name }.
source-unreachable = Nada respondeu em { $address }.
source-not-a-library = O aparelho em { $address } não é uma biblioteca de músicas.
source-not-the-one = Agora há outra biblioteca em { $address }. Procure de novo, ou digite o endereço da biblioteca.
source-needs-password = { $name } exige uma senha de leitura.
source-wrong-password = { $name } não aceitou essa senha.
source-failed = Não foi possível usar a biblioteca: { $why }
source-local-chosen = Depois da próxima reinicialização, esta máquina vai voltar a usar as próprias músicas.
factory-password-banner-library = Esta biblioteca ainda usa o PIN gerado por ela.
action-close = Fechar
group-screen = Tela
group-songs = Durante a música
singers-max-per-device-hint = Deixe vazio para não limitar.
singers-max-waiting-hint = Vale quando os cantores se revezam.
action-from-library = Da biblioteca de músicas
songs-from-library-hint = Estes vêm de uma biblioteca de músicas. Adicione, mova e remova lá.

# The licenses of the application, and of the libraries, fonts and sounds in it.
licenses-link = Licenças
licenses-about = As licenças do KaraokeMachine e das bibliotecas, fontes e sons que ele contém. Toque em um nome para ler a licença.

privacy-link = Política de privacidade
privacy-url = https://rrgmc.github.io/karaokemachine/docs/privacy-pt-BR.html
