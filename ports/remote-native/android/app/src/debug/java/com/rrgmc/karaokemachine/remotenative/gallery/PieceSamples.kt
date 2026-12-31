package com.rrgmc.karaokemachine.remotenative.gallery

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.Interaction
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.dp
import com.rrgmc.karaokemachine.remotenative.R
import com.rrgmc.karaokemachine.remotenative.app.isWide
import com.rrgmc.karaokemachine.remotenative.pieces.AddFilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.ButtonKind
import com.rrgmc.karaokemachine.remotenative.pieces.Connection
import com.rrgmc.karaokemachine.remotenative.pieces.ConnectionBanner
import com.rrgmc.karaokemachine.remotenative.pieces.ConnectionStrip
import com.rrgmc.karaokemachine.remotenative.pieces.EmptyState
import com.rrgmc.karaokemachine.remotenative.pieces.ExtraSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.FilterChips
import com.rrgmc.karaokemachine.remotenative.pieces.FilterMenu
import com.rrgmc.karaokemachine.remotenative.pieces.FilterOption
import com.rrgmc.karaokemachine.remotenative.pieces.ListHead
import com.rrgmc.karaokemachine.remotenative.pieces.LoadingState
import com.rrgmc.karaokemachine.remotenative.pieces.Mark
import com.rrgmc.karaokemachine.remotenative.pieces.MiniTransport
import com.rrgmc.karaokemachine.remotenative.pieces.MySongRow
import com.rrgmc.karaokemachine.remotenative.pieces.NameKind
import com.rrgmc.karaokemachine.remotenative.pieces.NameRow
import com.rrgmc.karaokemachine.remotenative.pieces.Notice
import com.rrgmc.karaokemachine.remotenative.pieces.NoticeHost
import com.rrgmc.karaokemachine.remotenative.pieces.NoticeSnackbar
import com.rrgmc.karaokemachine.remotenative.pieces.NowPlaying
import com.rrgmc.karaokemachine.remotenative.pieces.Offer
import com.rrgmc.karaokemachine.remotenative.pieces.OpenTransport
import com.rrgmc.karaokemachine.remotenative.pieces.PickerLines
import com.rrgmc.karaokemachine.remotenative.pieces.Player
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerAction
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerBar
import com.rrgmc.karaokemachine.remotenative.pieces.PlayerCard
import com.rrgmc.karaokemachine.remotenative.pieces.Position
import com.rrgmc.karaokemachine.remotenative.pieces.QrCard
import com.rrgmc.karaokemachine.remotenative.pieces.QueueEntry
import com.rrgmc.karaokemachine.remotenative.pieces.QueueRow
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteButton
import com.rrgmc.karaokemachine.remotenative.pieces.RemoteField
import com.rrgmc.karaokemachine.remotenative.pieces.RoundButton
import com.rrgmc.karaokemachine.remotenative.pieces.RowAnswer
import com.rrgmc.karaokemachine.remotenative.pieces.RowLine
import com.rrgmc.karaokemachine.remotenative.pieces.RowQuestion
import com.rrgmc.karaokemachine.remotenative.pieces.SearchField
import com.rrgmc.karaokemachine.remotenative.pieces.SegmentSwitch
import com.rrgmc.karaokemachine.remotenative.pieces.Singer
import com.rrgmc.karaokemachine.remotenative.pieces.SingerMenu
import com.rrgmc.karaokemachine.remotenative.pieces.Song
import com.rrgmc.karaokemachine.remotenative.pieces.SongRow
import com.rrgmc.karaokemachine.remotenative.pieces.TopTheme
import com.rrgmc.karaokemachine.remotenative.pieces.Transport
import com.rrgmc.karaokemachine.remotenative.pieces.Unavailable
import com.rrgmc.karaokemachine.remotenative.pieces.WideMiniTransport
import com.rrgmc.karaokemachine.remotenative.pieces.append
import com.rrgmc.karaokemachine.remotenative.pieces.show
import com.rrgmc.karaokemachine.remotenative.theme.palette
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch

/** A button that somebody holds, for as long as it is on the screen. */
@Composable
private fun pressed(): MutableInteractionSource = remember {
    object : MutableInteractionSource {
        // Repeated for a button that starts to listen later.
        override val interactions =
            MutableStateFlow<Interaction>(PressInteraction.Press(Offset.Zero))

        override suspend fun emit(interaction: Interaction) = Unit

        override fun tryEmit(interaction: Interaction) = true
    }
}

@Composable
internal fun ButtonSamples() {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        ButtonKind.entries.forEach { kind ->
            val icon = when (kind) {
                ButtonKind.Main -> R.drawable.icon_plus
                ButtonKind.Soft -> R.drawable.icon_person
                ButtonKind.Plain -> R.drawable.icon_star
                ButtonKind.Now -> R.drawable.icon_star_on
                ButtonKind.Destructive -> R.drawable.icon_close
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                RemoteButton("Adicionar", {}, kind = kind)
                RemoteButton("Pressed", {}, kind = kind, interactionSource = pressed())
                RemoteButton("Disabled", {}, kind = kind, enabled = false)
                RemoteButton("Busy", {}, kind = kind, isBusy = true)
                RoundButton("Adicionar", icon, {}, kind = kind)
                RoundButton("Pressed", icon, {}, kind = kind, interactionSource = pressed())
                RoundButton("Disabled", icon, {}, kind = kind, enabled = false)
            }
        }
        Unavailable("The queue is not empty, so the machine plays the next song.") { enabled ->
            RemoteButton("Play something", {}, enabled = enabled)
        }
        RemoteButton("Procurar a máquina outra vez", {}, Modifier.fillMaxWidth(), ButtonKind.Main)
    }
}

@Composable
internal fun SongRowSamples() {
    // The switch is the one above a list. The first row answers, so that the star and the badge can be tried.
    var showsExtras by remember { mutableStateOf(true) }
    var isFavorite by remember { mutableStateOf(true) }
    var badge by remember { mutableStateOf<RowAnswer?>(null) }
    val scope = rememberCoroutineScope()

    @Composable
    fun row(song: Song, badge: RowAnswer? = null, star: () -> Unit = {}, queue: () -> Unit = {}) {
        SongRow(
            song,
            Samples.songLabels,
            badge = badge,
            queue = queue,
            star = star,
            link = {},
            extras = if (showsExtras) Samples.songExtras else emptyList(),
            removal = if (song.isFavorite) Samples.songRemoval else null,
        )
        RowLine()
    }

    Column {
        ExtraSwitch("Show more controls", showsExtras, { showsExtras = it }, Modifier.padding(16.dp, 8.dp))
        row(
            Song("Paper Lanterns", "The Tin Sparrows", "#1001", "4:29", listOf("English"), isFavorite = isFavorite),
            badge,
            star = { isFavorite = !isFavorite },
            queue = {
                badge = RowAnswer("queued")
                scope.launch {
                    delay(RowAnswer.MILLISECONDS)
                    badge = null
                }
            },
        )
        row(
            Song(
                "Rua Sem Fim",
                "Banda Maré Alta",
                "#2044",
                "3:52",
                listOf("Português", "samba"),
                Singer("Marina", 3),
            ),
        )
        row(
            Song(
                "${Samples.LONG_TITLE} (Ao Vivo)",
                "${Samples.LONG_ARTIST} e Convidados",
                "#10388",
                "11:07",
                listOf("Português", "romântica", "ao vivo", "anos 80"),
                Singer("Maria Eduarda da Conceição", 0),
                isFavorite = true,
            ),
        )
        row(
            Song("Queued Song", "The Tin Sparrows", "#7", "2:58"),
            RowAnswer("é a próxima", RowAnswer.Level.Now),
        )
        SongRow(
            Song("Glass Mountain", "Copper Lake", "#88", "4:02"),
            Samples.songLabels,
            question = RowQuestion("Already in the queue.", "Ask anyway", "Leave it") {},
        )
        RowLine()
        // No artist and no length, on a phone that may only look.
        SongRow(Song("Harbor", number = "#12"), Samples.songLabels)
        RowLine()
        // Under a ⋯ that is off.
        SongRow(
            Song("Paper Moon", "Copper Lake", "#90", "3:12"), Samples.songLabels, queue = {}, star = {}, link = {},
        )
    }
}

@Composable
internal fun QueueRowSamples() {
    @Composable
    fun row(entry: QueueEntry) {
        QueueRow(entry, actions = Samples.queueActions)
        RowLine()
    }

    Column {
        row(QueueEntry("Paper Lanterns", 1, "The Tin Sparrows", Singer("Ana", 1), "< 1 min"))
        row(QueueEntry("Rua Sem Fim", 2, "Banda Maré Alta", Singer("Beto", 2), "~7 min", "Suas músicas"))
        row(QueueEntry("Harbor", 3, "Copper Lake", wait = "~10 min"))
        row(
            QueueEntry(
                "${Samples.LONG_TITLE} (Ao Vivo)",
                114,
                "${Samples.LONG_ARTIST} e Convidados",
                Singer("Maria Eduarda da Conceição", 4),
                "~135 min",
            ),
        )
        ListHead("Your songs")
        MySongRow("Paper Lanterns", "In the queue, place 2", "Cancel this song", singer = "Nina", cancel = {})
        RowLine()
        MySongRow("Harbor", "Playing now", "Cancel this song")
        ListHead("Waiting for a turn (1)", setOpen = {})
        // A request that waits for its turn, and a phone that may not change the queue.
        QueueRow(QueueEntry("Glass Mountain", singer = Singer("Nina", 5)))
        // Every color a singer can have.
        FlowRow(Modifier.padding(16.dp), Arrangement.spacedBy(12.dp)) {
            repeat(8) { id ->
                Text(buildAnnotatedString { append(Singer("Singer ${id + 1}", id), palette) })
            }
        }
    }
}

@Composable
internal fun NameRowSamples() {
    Column {
        NameRow(NameKind.Artist, "The Tin Sparrows", "12 songs", {})
        RowLine()
        NameRow(NameKind.Artist, "${Samples.LONG_ARTIST} e Convidados", "1 música", {})
        RowLine()
        NameRow(NameKind.Folder, "Para cantar em dupla", "8 músicas", {})
        RowLine()
        NameRow(NameKind.Folder, "Songs that everybody at the table knows by heart", "134 songs", {})
    }
}

@Composable
internal fun FilterSamples() {
    var language by remember { mutableStateOf<String?>("pt") }
    var letter by remember { mutableStateOf<String?>(null) }
    var singer by remember { mutableIntStateOf(0) }
    var mode by remember { mutableStateOf("Songs") }
    var showsExtras by remember { mutableStateOf(false) }
    val tags = remember { mutableStateListOf("samba", "anos 80", "música para cantar com a família inteira") }
    @Composable
    fun switch() = SegmentSwitch(
        listOf("Songs", "Artists", "Favorites").map { it to it }, mode, { mode = it }, starred = "Favorites",
    )

    @Composable
    fun filters() {
        PickerLines(
            fills = !isWide,
            switch = { ExtraSwitch("Show more controls", showsExtras, { showsExtras = it }) },
        ) {
            FilterMenu(
                "Language",
                "All",
                listOf(FilterOption("en", "English (58)"), FilterOption("pt", "Português (31)")),
                language,
                { language = it },
            )
            FilterMenu("First letter", "All", listOf("A", "B", "C").map { FilterOption(it, it) }, letter, { letter = it })
            AddFilterMenu("Adicionar tag", listOf(FilterOption("rock", "rock (12)")), { tags += it })
        }
        FilterChips(tags, "Remover tag", "Limpar tudo", { tags -= it }, { tags.clear() })
    }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        switch()
        filters()
        SingerMenu(
            "Quem está cantando", listOf(Singer("Marina", 3), Singer("Beto", 2)), singer, { singer = it },
        )
        // The same over the favorites.
        TopTheme(isFavorites = true) {
            Column(Modifier.background(palette.nowSoft).padding(16.dp), Arrangement.spacedBy(8.dp)) {
                switch()
                filters()
            }
        }
    }
}

@Composable
internal fun SearchSamples() {
    var text by remember { mutableStateOf("lantern") }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SearchField(text, "Song or number", "Clear search", { text = it })
        SearchField("", "Música ou número", "Limpar busca", {})
        RemoteField("", {}, Modifier.fillMaxWidth(), "Endereço da máquina", "karaoke.example:8177")
    }
}

@Composable
internal fun BannerSamples() {
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        NoticeSnackbar(Notice("Queued: Paper Lanterns", Notice.Level.Good))
        NoticeSnackbar(
            Notice(
                "“Quando a Chuva Voltar Pela Janela da Cozinha” entrou na fila, mas não foi possível adiantá-la.",
                Notice.Level.Now,
            ),
        )
        NoticeSnackbar(Notice("The queue is full.", Notice.Level.Alert))
        NoticeSnackbar(Notice("Você está cantando como Marina."))
        ConnectionStrip(Connection.Trying("Reconnecting…"))
        ConnectionStrip(
            Connection.Lost("A máquina de karaokê não está acessível.", "tentando karaoke.example:8177"),
        )
    }
}

@Composable
internal fun PlayerSamples() {
    Column(verticalArrangement = Arrangement.spacedBy(32.dp)) {
        LivePlayer()
        // A video song, in Portuguese: three controls that it refuses, each with its reason.
        PlayerCard(
            Player(
                Samples.playingLong,
                Position(0.05f, "0:31", "11:07", "Quanto da música já tocou"),
                key = Player.Step(
                    "Tom",
                    "0",
                    "Descer tom",
                    "Subir tom",
                    "redefinir",
                    "O tom não muda em uma música em vídeo.",
                ),
                tempo = Player.Step(
                    "Ritmo",
                    "100%",
                    "Mais devagar",
                    "Mais rápido",
                    "redefinir",
                    "O ritmo não muda em uma música em vídeo.",
                ),
                volume = Player.Volume("Música", 80),
                melody = Player.Melody(
                    "Melodia guia",
                    isOn = false,
                    "Não foi possível encontrar a melodia guia nesta música.",
                ),
            ),
            act = {},
        )
        PlayerCard(
            Player(
                NowPlaying("Nothing playing", warning = "The karaoke player is not connected."),
                Position(0f, "--:--", "--:--", "How much has played"),
                demo = Player.Demo("Demo song", "Play something"),
                key = Player.Step("Key", "0", "Key down", "Key up", "reset"),
                volume = Player.Volume("Music", 80),
                noSong = "Nothing is playing.",
            ),
            act = {},
        )
    }
}

/** A card that answers, so that every control can be tried. */
@Composable
private fun LivePlayer() {
    var key by remember { mutableIntStateOf(-2) }
    var tempo by remember { mutableIntStateOf(100) }
    var volume by remember { mutableIntStateOf(80) }
    var melody by remember { mutableStateOf(true) }
    PlayerCard(
        Player(
            Samples.playing,
            Samples.position,
            key = Player.Step("Key", if (key > 0) "+$key" else "$key", "Key down", "Key up", "reset"),
            tempo = Player.Step("Tempo", "$tempo%", "Slower", "Faster", "reset"),
            volume = Player.Volume("Music", volume),
            melody = Player.Melody("Guide melody", melody),
        ),
        act = { action ->
            when (action) {
                PlayerAction.KeyDown -> key -= 1
                PlayerAction.KeyUp -> key += 1
                PlayerAction.KeyReset -> key = 0
                PlayerAction.TempoDown -> tempo -= 5
                PlayerAction.TempoUp -> tempo += 5
                PlayerAction.TempoReset -> tempo = 100
                is PlayerAction.Volume -> volume = action.level
                is PlayerAction.Melody -> melody = action.on
                else -> {}
            }
        },
    )
}

@Composable
internal fun MiniTransportSamples() {
    var isPlaying by remember { mutableStateOf(true) }

    @Composable
    fun mini(now: NowPlaying, transport: Transport, startsOpen: Boolean) {
        var isOpen by remember { mutableStateOf(startsOpen) }
        MiniTransport(now, transport, "Show controls", "Hide controls", isOpen, { isOpen = it }, { action ->
            if (action == PlayerAction.Play) isPlaying = true
            if (action == PlayerAction.Pause) isPlaying = false
        })
    }

    Column(verticalArrangement = Arrangement.spacedBy(24.dp)) {
        mini(Samples.playing, Samples.transport(isPlaying), true)
        mini(Samples.playingLong, Samples.transportPortuguese, true)
        mini(NowPlaying("Rua Sem Fim", "Banda Maré Alta", "para Beto"), Samples.transportPortuguese, false)
        mini(NowPlaying("Nothing playing"), Samples.transport(false, noSong = "Nothing is playing."), true)
    }
}

@Composable
internal fun PlayerBarSamples() {
    Column(Modifier.padding(vertical = 16.dp), Arrangement.spacedBy(24.dp)) {
        listOf(Samples.playing, Samples.playingLong, NowPlaying("Rua Sem Fim", "Banda Maré Alta")).forEach { now ->
            PlayerBar(now, Samples.position, "Show the player", {}, windowInsets = WindowInsets())
        }
        // Above the queue of the same window.
        var isOpen by remember { mutableStateOf(true) }
        val place = Modifier.padding(horizontal = 16.dp)
        WideMiniTransport(
            Samples.playing, Samples.transport(true), "Show controls", "Hide controls", isOpen, { isOpen = it }, {},
            // It would fold before the picture is taken.
            place, isHeard = true,
        )
        OpenTransport(Samples.playingLong, Samples.transportPortuguese, {}, place)
    }
}

@Composable
internal fun StateSamples() {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        EmptyState(R.drawable.icon_search, "Nothing matches “lantern”.")
        EmptyState(
            R.drawable.icon_star,
            "Nenhuma favorita ainda.",
            hint = "Toque na estrela de uma música para criar uma pasta.",
        )
        EmptyState(
            R.drawable.icon_queue,
            "The queue is empty.",
            hint = "Find a song on the Songs tab, and press + on it.",
            offer = Offer("Find a song") {},
        )
        LoadingState("Procurando a máquina de karaokê nesta rede…")
        LoadingState("Copying the songs to this phone…", fraction = 0.4f)
    }
}

@Composable
internal fun QrSamples() {
    Column(verticalArrangement = Arrangement.spacedBy(24.dp)) {
        QrCard(remember { Samples.qrCode("KM Native") }, "Code for Duets")
        QrCard(remember { Samples.qrCode("0123456789".repeat(60)) }, "Código de Duetos")
    }
}

/** Some of the pieces together, in Material's own bars and list, as a screen will hold them. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun ScreenSample(modifier: Modifier = Modifier) {
    val notices = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    LaunchedEffect(notices) { notices.show(Notice("Queued: Paper Lanterns", Notice.Level.Good)) }
    ConnectionBanner(Connection.Lost("The karaoke machine cannot be reached."), modifier) {
        Scaffold(
            topBar = { TopAppBar({ Text("Songs") }) },
            bottomBar = {
                NavigationBar {
                    listOf(
                        "Songs" to R.drawable.icon_note,
                        "Now" to R.drawable.icon_play,
                        "Queue" to R.drawable.icon_queue,
                        "Host" to R.drawable.icon_person,
                        "Setup" to R.drawable.icon_gear,
                    ).forEachIndexed { index, (name, icon) ->
                        NavigationBarItem(index == 0, {}, { Mark(icon, size = 24.dp) }, label = { Text(name) })
                    }
                }
            },
            snackbarHost = { NoticeHost(notices) },
        ) { inside ->
            LazyColumn(Modifier.fillMaxWidth(), rememberLazyListState(), inside) {
                item {
                    SongRow(
                        Song("Paper Lanterns", "The Tin Sparrows", "#1001", "4:29", listOf("English"), isFavorite = true),
                        Samples.songLabels,
                        queue = { scope.launch { notices.show(Notice("The queue is full.", Notice.Level.Alert)) } },
                        star = {},
                        link = {},
                    )
                    RowLine()
                }
                item {
                    SongRow(
                        Song("Rua Sem Fim", "Banda Maré Alta", "#2044", "3:52", listOf("Português", "samba")),
                        Samples.songLabels,
                        badge = RowAnswer("na fila"),
                        queue = {},
                        star = {},
                        link = {},
                    )
                    RowLine()
                }
                item {
                    NameRow(NameKind.Artist, "Copper Lake", "12 songs", {})
                    RowLine()
                }
                item { NameRow(NameKind.Folder, "Para cantar em dupla", "8 músicas", {}) }
            }
        }
    }
}
