import { ref } from 'vue'
import { defaultLibraryFilter, type LibraryFilter } from './library-view.ts'

/** Kept for the whole session, so returning from an instance does not reset the library. */
export const libraryFilter = ref<LibraryFilter>({ ...defaultLibraryFilter })
