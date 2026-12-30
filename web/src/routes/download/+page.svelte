<script lang="ts">
	import ToolPage from '#lib/ToolPage.svelte';

	const releases = 'https://github.com/mojumderopi/scientific-calculator-cse101/releases/latest';
</script>

<ToolPage>
	<p>
		<a
			class="inline-block rounded-sm border border-ink bg-ink px-5 py-3 text-lg text-pad"
			href={releases}>Download from GitHub</a
		>
	</p>
	<dl class="results">
		<dt class="whitespace-nowrap">Windows 10 and 11</dt>
		<dd><span>The file ending in <b>.exe</b></span></dd>
		<dt>Android 8 and newer</dt>
		<dd><span>The file ending in <b>.apk</b></span></dd>
		<dt>macOS</dt>
		<dd><span>The file ending in <b>.dmg</b></span></dd>
		<dt>Linux</dt>
		<dd>
			<span>The <b>.AppImage</b> for any system, or the <b>.deb</b> for Debian and Ubuntu</span>
		</dd>
	</dl>
	{#snippet about()}
		<h2>If your computer or phone warns you</h2>
		<p>
			The app is not signed with a paid certificate yet, so your computer cannot tell who
			made it. On Windows, choose More info and then Run anyway. On a Mac, open System Settings, go to
			Privacy &amp; Security and choose Open Anyway. On Android, allow your browser to install apps when
			it asks. The source code is on the same GitHub page if you
			want to check it or build it yourself.
		</p>
		<h2>Or install it from the browser</h2>
		<p>
			This website works offline after the first visit. In Chrome or Edge, choose Install in the
			address bar. On an iPhone or iPad, tap Share and then Add to Home Screen. On Android, open the
			menu and choose Install app or Add to Home screen.
		</p>
	{/snippet}
</ToolPage>
