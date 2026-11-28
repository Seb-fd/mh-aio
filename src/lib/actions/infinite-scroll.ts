import type { Action } from 'svelte/action'

/**
 * Infinite-scroll sentinel. Calls `onEnter` whenever the sentinel scrolls
 * within `rootMargin` of the viewport. Observation is viewport-relative, so it
 * works with the app's nested `main` scroller. The host `{#if hasMore}` guard
 * removes the sentinel (disconnecting the observer) once the list is complete;
 * re-created sentinels re-attach automatically, so filter resets keep working.
 */
export const infiniteScroll: Action<HTMLElement, () => void> = (node, onEnter) => {
  if (typeof IntersectionObserver === 'undefined') return {}
  const io = new IntersectionObserver(
    (entries) => {
      if (entries.some((e) => e.isIntersecting)) onEnter()
    },
    { rootMargin: '600px 0px' },
  )
  io.observe(node)
  return {
    update(next: () => void) {
      onEnter = next
    },
    destroy() {
      io.disconnect()
    },
  }
}
