/**
 * Shared types for `WorkspaceShell`.
 *
 * These live outside the component because types declared in a Svelte instance
 * `<script lang="ts">` are not module exports — only a `<script module>` block
 * or a plain `.ts` file can be re-exported. A separate file keeps the component
 * free of a second script block and lets consumers import the type without
 * pulling in the component.
 */

/** One tab within a workspace — a view over the workspace's already-loaded data. */
export interface Lens {
	/** Stable key; also the value written to the `lens` URL param. */
	id: string;
	label: string;
	/**
	 * Optional lucide icon component. Typed loosely because lucide-svelte's
	 * exported component type differs across Svelte 4/5 typings; the codebase
	 * uses the same convention in `StatCard` and the feature registries.
	 */
	// eslint-disable-next-line @typescript-eslint/no-explicit-any
	icon?: any;
	/** Optional count badge (e.g. number of findings in this lens). */
	badge?: number | null;
	/** Renders the tab dimmed and unclickable, with `disabledReason` on hover. */
	disabled?: boolean;
	disabledReason?: string;
}
