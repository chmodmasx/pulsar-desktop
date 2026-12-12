<script lang="ts">
	// Settings → Security → Paired devices: the clients this HOST trusts by key (they
	// connect without a password or the Allow/Deny popup; 2FA still applies). Removing one
	// makes it ask for a password again.
	import { onMount } from 'svelte';
	import Icon from '#lib/Icon.svelte';
	import Modal from '#lib/Modal.svelte';
	import { api, onPairedDevicesChanged, type PairedDevice } from '#lib/api.js';
	import { t, i18n } from '#lib/i18n.svelte.js';

	let list = $state<PairedDevice[]>([]);
	let loaded = $state(false);

	async function refresh() {
		try {
			list = await api.listPairedDevices();
		} catch {
			/* keep the last list */
		}
		loaded = true;
	}

	onMount(() => {
		refresh();
		let off: (() => void) | null = null;
		let dead = false;
		onPairedDevicesChanged(refresh).then((u) => (dead ? u() : (off = u)));
		return () => {
			dead = true;
			off?.();
		};
	});

	// Removing asks first: the device then needs a password again, and a misclick on the
	// list used to drop it at once.
	let confirmDev = $state<PairedDevice | null>(null);
	async function revoke() {
		const d = confirmDev;
		confirmDev = null;
		if (!d) return;
		await api.revokePairedDevice(d.key).catch(() => false);
		await refresh();
	}

	let rememberDev = $state<PairedDevice | null>(null);
	async function setRemember(d: PairedDevice, enabled: boolean) {
		rememberDev = null;
		const changed = await api.setPairedScreenRemember(d.key, enabled).catch(() => false);
		await refresh();
		if (!changed) console.warn('Could not change screen-sharing consent');
	}

	const fmt = (ms: number) => (ms ? new Date(ms).toLocaleString(i18n.lang) : '—');
</script>

<div class="srow col">
	<div class="st"><b>{t('settings.paired')}</b><span>{t('settings.pairedDesc')}</span></div>
	{#if loaded && list.length === 0}
		<p class="empty">{t('settings.pairedEmpty')}</p>
	{:else}
		<ul class="plist">
			{#each list as d (d.key)}
				<li>
					<div class="device-head">
						<div class="pic"><Icon name="link" size={16} /></div>
						<div class="who">
							<b>{d.name || d.id}</b>
							<span class="mono selectable">{d.id} · {d.fingerprint}</span>
							<span>
								{t('settings.pairedSince', { d: fmt(d.pairedAt) })}
								{#if d.lastSeen}· {t('settings.pairedLastSeen', { d: fmt(d.lastSeen) })}{/if}
							</span>
						</div>
						<button class="btn btn-ghost" aria-label={`${t('settings.pairedRevoke')}: ${d.name || d.id}`} onclick={() => (confirmDev = d)}>
							{t('settings.pairedRevoke')}
						</button>
					</div>
					{#if typeof d.rememberScreen === 'boolean'}
						<div class="screen-permission">
							<div class="st">
								<b>{t('settings.pairedRememberScreen')}</b>
								<span>{t('settings.pairedRememberDesc')}</span>
							</div>
							<button class="toggle" class:on={d.rememberScreen}
								aria-pressed={d.rememberScreen}
								aria-label={`${t('settings.pairedRememberScreen')}: ${d.name || d.id}`}
								onclick={() => d.rememberScreen ? setRemember(d, false) : (rememberDev = d)}>
								<span class="knob"></span>
							</button>
						</div>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</div>

{#if rememberDev}
	<Modal title={t('settings.pairedRememberScreen')} onClose={() => (rememberDev = null)}>
		<p class="confirm">{t('settings.pairedRememberConfirm', { name: rememberDev.name || rememberDev.id })}</p>
		<div class="cacts">
			<button class="btn btn-ghost" onclick={() => (rememberDev = null)}>{t('pw.cancel')}</button>
			<button class="btn btn-primary" onclick={() => rememberDev && setRemember(rememberDev, true)}>{t('settings.pairedRememberScreen')}</button>
		</div>
	</Modal>
{/if}

{#if confirmDev}
	<Modal title={t('settings.pairedRevokeTitle')} onClose={() => (confirmDev = null)}>
		<p class="confirm">{t('settings.pairedRevokeConfirm', { name: confirmDev.name || confirmDev.id })}</p>
		<div class="cacts">
			<button class="btn btn-ghost" onclick={() => (confirmDev = null)}>{t('pw.cancel')}</button>
			<button class="btn btn-primary danger" onclick={revoke}>{t('settings.pairedRevoke')}</button>
		</div>
	</Modal>
{/if}

<style>
	.confirm {
		margin: 0 0 18px;
		color: var(--text-muted);
		line-height: 1.5;
	}
	.cacts {
		display: flex;
		justify-content: flex-end;
		gap: 10px;
	}
	.danger {
		background: var(--danger);
		border-color: var(--danger);
	}
	.srow.col {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 10px;
		padding: 16px 0;
		border-bottom: 1px solid var(--border);
	}
	.st b {
		font-size: 14px;
		font-weight: 600;
		display: block;
	}
	.st span {
		font-size: 12.5px;
		color: var(--text-faint);
		margin-top: 3px;
		line-height: 1.45;
		display: block;
		max-width: 60ch;
	}
	.empty {
		margin: 0;
		font-size: 12.5px;
		color: var(--text-faint);
	}
	.plist {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
	.plist li {
		display: flex;
		flex-direction: column;
		align-items: stretch;
		gap: 12px;
		padding: 10px 12px;
		border: 1px solid var(--border);
		border-radius: 10px;
		background: var(--surface);
	}
	.device-head {
		display: flex;
		align-items: center;
		gap: 12px;
		min-width: 0;
	}
	.screen-permission {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 12px;
		padding-top: 12px;
		border-top: 1px solid var(--border);
	}
	.screen-permission .st {
		flex: 1;
		min-width: 0;
	}
	.screen-permission .st b {
		font-size: 13px;
	}
	.screen-permission .toggle {
		flex: none;
	}
	.pic {
		width: 32px;
		height: 32px;
		border-radius: 8px;
		display: grid;
		place-items: center;
		background: var(--accent-soft);
		color: var(--accent-fg);
		flex: none;
	}
	.who {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 2px;
	}
	.who b {
		font-size: 13.5px;
		font-weight: 600;
	}
	.who span {
		font-size: 11.5px;
		color: var(--text-faint);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.mono {
		font-family: var(--font-mono);
	}
</style>
