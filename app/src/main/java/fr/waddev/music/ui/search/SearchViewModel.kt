package fr.waddev.music.ui.search

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import fr.waddev.music.data.subsonic.SearchResult
import fr.waddev.music.data.subsonic.SubsonicClient
import kotlinx.coroutines.FlowPreview
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.debounce
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch

sealed interface SearchState {
    data object Empty : SearchState
    data object Loading : SearchState
    data class Results(val value: SearchResult) : SearchState
    data class Error(val message: String) : SearchState
}

@OptIn(FlowPreview::class)
class SearchViewModel(private val client: SubsonicClient) : ViewModel() {
    private val query = MutableStateFlow("")
    private val mutableResults = MutableStateFlow<SearchState>(SearchState.Empty)
    val results: StateFlow<SearchState> = mutableResults

    init {
        viewModelScope.launch {
            query.debounce(300).distinctUntilChanged().collectLatest { q ->
                if (q.isBlank()) {
                    mutableResults.value = SearchState.Empty
                } else {
                    mutableResults.value = SearchState.Loading
                    try { mutableResults.value = SearchState.Results(client.search(q)) }
                    catch (e: Exception) { mutableResults.value = SearchState.Error("Recherche impossible") }
                }
            }
        }
    }

    fun onQuery(q: String) {
        query.value = q
        if (q.isBlank()) mutableResults.value = SearchState.Empty
    }
}
