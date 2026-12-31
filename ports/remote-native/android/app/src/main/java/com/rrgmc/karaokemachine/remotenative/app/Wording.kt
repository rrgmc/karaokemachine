package com.rrgmc.karaokemachine.remotenative.app

import com.rrgmc.karaokemachine.remotenative.core.WordValue
import com.rrgmc.karaokemachine.remotenative.core.WordsInterface
import java.util.concurrent.ConcurrentHashMap

/**
 * Every sentence of the app, from the Rust catalogs, in the person's language.
 *
 * `store.words("tab-songs")` is one. **Write the key out, right after the bracket**: that is how
 * `task lint:native-words` finds it and checks that the catalog has it.
 */
class Wording(private val catalog: WordsInterface) {
    /** Each row of a list asks for the same few sentences, and a call into Rust copies the text. */
    private val asked = ConcurrentHashMap<String, String>()

    operator fun invoke(key: String): String = asked.getOrPut(key) { catalog.text(key) }

    /** With a count for each name in the sentence. The language picks the plural. */
    operator fun invoke(key: String, vararg counts: Pair<String, Int>): String =
        catalog.textWith(key, counts.associate { (name, count) -> name to WordValue.Number(count.toLong()) })
}
