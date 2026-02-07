<script lang="ts">
	/**
	 * VERTEX Lock Screen
	 *
	 * Displays when the app is locked and requires PIN or password to unlock.
	 * Features racing lights, lens flare, and ambient effects.
	 * Supports PIN/password reset workflow via secret reset code.
	 */

	import { Lock, Unlock, AlertCircle, KeyRound, Check, Eye, EyeOff, Key } from 'lucide-svelte';
	import { settingsState, type AuthMethod } from '$lib/state/settings.svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import VertexIcon from '$components/atoms/VertexIcon.svelte';

	let credentialInput = $state('');
	let error = $state('');
	let isUnlocking = $state(false);
	let attempts = $state(0);
	let showPassword = $state(false);
	const MAX_ATTEMPTS = 5;
	const RESET_CODE = '1234567890';

	// Get the current auth method from settings
	const authMethod = $derived(settingsState.currentAuthMethod);
	const isPasswordMode = $derived(authMethod === 'password');

	// Reset workflow state
	let isResetMode = $state(false);
	let resetAuthMethod = $state<AuthMethod>('pin');
	let newCredential = $state('');
	let confirmCredential = $state('');
	let resetError = $state('');
	let isSettingAuth = $state(false);
	let passwordStrength = $state<{
		score: number;
		strength: 'weak' | 'fair' | 'good' | 'strong';
		meetsRequirements: boolean;
		feedback: string[];
	} | null>(null);

	async function handleUnlock() {
		if (!credentialInput) {
			error = isPasswordMode ? 'Please enter your password' : 'Please enter your PIN';
			return;
		}

		// Check for secret reset code - enters reset mode instead of direct unlock
		if (credentialInput === RESET_CODE) {
			isResetMode = true;
			error = '';
			credentialInput = '';
			attempts = 0;
			resetAuthMethod = authMethod; // Default to current method
			return;
		}

		if (attempts >= MAX_ATTEMPTS) {
			error = 'Too many failed attempts. Please restart the application.';
			return;
		}

		isUnlocking = true;
		error = '';

		const success = await settingsState.unlock(credentialInput);

		isUnlocking = false;

		if (success) {
			credentialInput = '';
			attempts = 0;
		} else {
			attempts++;
			const credType = isPasswordMode ? 'password' : 'PIN';
			error = `Incorrect ${credType}. ${MAX_ATTEMPTS - attempts} attempts remaining.`;
			credentialInput = '';
		}
	}

	async function handleSetNewAuth() {
		resetError = '';

		const isPinMethod = resetAuthMethod === 'pin';

		// Validate new credential
		if (!newCredential) {
			resetError = isPinMethod ? 'Please enter a new PIN' : 'Please enter a new password';
			return;
		}

		if (isPinMethod) {
			if (newCredential.length < 4 || newCredential.length > 8) {
				resetError = 'PIN must be 4-8 characters';
				return;
			}
		} else {
			if (newCredential.length < 8) {
				resetError = 'Password must be at least 8 characters';
				return;
			}
			// Check password strength
			if (passwordStrength && !passwordStrength.meetsRequirements) {
				resetError = 'Password does not meet requirements';
				return;
			}
		}

		if (!confirmCredential) {
			resetError = isPinMethod ? 'Please confirm your new PIN' : 'Please confirm your new password';
			return;
		}

		if (newCredential !== confirmCredential) {
			resetError = isPinMethod ? 'PINs do not match' : 'Passwords do not match';
			confirmCredential = '';
			return;
		}

		isSettingAuth = true;

		try {
			// First reset the old auth lock
			await settingsState.resetPinLock();

			// Set the new credential based on method
			let success: boolean;
			if (isPinMethod) {
				success = await settingsState.setPin(newCredential);
			} else {
				success = await settingsState.setPassword(newCredential);
			}

			if (success) {
				// Clear state and unlock
				newCredential = '';
				confirmCredential = '';
				isResetMode = false;
				isSettingAuth = false;
				passwordStrength = null;
				// App is now unlocked with new auth set
			} else {
				resetError = isPinMethod ? 'Failed to set new PIN. Please try again.' : 'Failed to set new password. Please try again.';
				isSettingAuth = false;
			}
		} catch (e) {
			resetError = 'An error occurred. Please try again.';
			isSettingAuth = false;
		}
	}

	async function checkPasswordStrength() {
		if (resetAuthMethod === 'password' && newCredential.length >= 4) {
			passwordStrength = await settingsState.validatePasswordStrength(newCredential);
		} else {
			passwordStrength = null;
		}
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') {
			if (isResetMode) {
				handleSetNewAuth();
			} else {
				handleUnlock();
			}
		}
	}

	function cancelReset() {
		isResetMode = false;
		newCredential = '';
		confirmCredential = '';
		resetError = '';
		passwordStrength = null;
	}

	function toggleShowPassword() {
		showPassword = !showPassword;
	}

	function getStrengthColor(strength: string): string {
		switch (strength) {
			case 'weak': return 'var(--theme-error, #ff3366)';
			case 'fair': return 'var(--theme-warning, #ff9900)';
			case 'good': return 'var(--theme-info, #00aaff)';
			case 'strong': return 'var(--theme-success, #00ff88)';
			default: return 'var(--theme-text-tertiary)';
		}
	}
</script>

{#if settingsState.isLocked}
	<div class="lock-screen">
		<!-- Ambient Background Effects -->
		<div class="ambient-layer">
			<div class="ambient-orb orb-1"></div>
			<div class="ambient-orb orb-2"></div>
			<div class="ambient-orb orb-3"></div>
			<div class="grid-overlay"></div>
			<div class="scanline"></div>
		</div>

		<!-- Full Window Racing Borders -->
		<div class="window-racing-borders">
			<div class="racing-border racing-top"></div>
			<div class="racing-border racing-right"></div>
			<div class="racing-border racing-bottom"></div>
			<div class="racing-border racing-left"></div>
		</div>

		<!-- Floating Particles -->
		<div class="particles">
			{#each Array(12) as _, i}
				<div
					class="particle"
					style="
						--x: {10 + Math.random() * 80}%;
						--delay: {i * 0.8}s;
						--duration: {8 + Math.random() * 6}s;
						--size: {2 + Math.random() * 3}px;
					"
				></div>
			{/each}
		</div>

		<!-- Login Window Container -->
		<div class="lock-container">
			<!-- Rotating Lens Flare -->
			<div class="lens-flare-container">
				<div class="lens-flare flare-1"></div>
				<div class="lens-flare flare-2"></div>
				<div class="lens-flare flare-3"></div>
				<div class="lens-orbit"></div>
			</div>

			<!-- Main Login Card -->
			<div class="lock-content">
				<!-- Card Racing Borders -->
				<div class="card-racing card-racing-top"></div>
				<div class="card-racing card-racing-right"></div>
				<div class="card-racing card-racing-bottom"></div>
				<div class="card-racing card-racing-left"></div>

				<!-- Corner Accents -->
				<div class="corner-accent top-left"></div>
				<div class="corner-accent top-right"></div>
				<div class="corner-accent bottom-left"></div>
				<div class="corner-accent bottom-right"></div>

				<div class="lock-icon">
					<VertexIcon size={140} />
					<div class="icon-pulse"></div>
					<div class="icon-ring ring-1"></div>
					<div class="icon-ring ring-2"></div>
				</div>

				{#if isResetMode}
				<!-- Auth Reset Mode -->
				<h1 class="lock-title">
					{#if resetAuthMethod === 'pin'}
						<span class="title-char" style="--i: 0">P</span>
						<span class="title-char" style="--i: 1">I</span>
						<span class="title-char" style="--i: 2">N</span>
					{:else}
						<span class="title-char" style="--i: 0">P</span>
						<span class="title-char" style="--i: 1">a</span>
						<span class="title-char" style="--i: 2">s</span>
						<span class="title-char" style="--i: 3">s</span>
						<span class="title-char" style="--i: 4">w</span>
						<span class="title-char" style="--i: 5">o</span>
						<span class="title-char" style="--i: 6">r</span>
						<span class="title-char" style="--i: 7">d</span>
					{/if}
					<span class="title-spacer"></span>
					<span class="title-char dim" style="--i: 8">R</span>
					<span class="title-char dim" style="--i: 9">e</span>
					<span class="title-char dim" style="--i: 10">s</span>
					<span class="title-char dim" style="--i: 11">e</span>
					<span class="title-char dim" style="--i: 12">t</span>
				</h1>
				<p class="lock-subtitle">
					{resetAuthMethod === 'pin' ? 'Create a new PIN to continue' : 'Create a new password to continue'}
				</p>

				<!-- Auth method selector -->
				<div class="auth-method-selector">
					<button
						class="method-btn"
						class:active={resetAuthMethod === 'pin'}
						onclick={() => { resetAuthMethod = 'pin'; newCredential = ''; confirmCredential = ''; passwordStrength = null; }}
						disabled={isSettingAuth}
					>
						<KeyRound size={16} />
						PIN
					</button>
					<button
						class="method-btn"
						class:active={resetAuthMethod === 'password'}
						onclick={() => { resetAuthMethod = 'password'; newCredential = ''; confirmCredential = ''; }}
						disabled={isSettingAuth}
					>
						<Key size={16} />
						Password
					</button>
				</div>

				<div class="pin-form">
					<div class="input-wrapper">
						<input
							type={resetAuthMethod === 'password' && showPassword ? 'text' : 'password'}
							bind:value={newCredential}
							onkeydown={handleKeydown}
							oninput={checkPasswordStrength}
							placeholder={resetAuthMethod === 'pin' ? 'New PIN (4-8 chars)' : 'New password (8+ chars)'}
							maxlength={resetAuthMethod === 'pin' ? 8 : 128}
							class="pin-input"
							disabled={isSettingAuth}
							autofocus
						/>
						{#if resetAuthMethod === 'password'}
							<button class="toggle-password" onclick={toggleShowPassword} type="button">
								{#if showPassword}
									<EyeOff size={18} />
								{:else}
									<Eye size={18} />
								{/if}
							</button>
						{/if}
						<div class="input-glow"></div>
					</div>

					{#if resetAuthMethod === 'password' && passwordStrength && newCredential.length >= 4}
						<div class="password-strength">
							<div class="strength-bar">
								<div
									class="strength-fill"
									style="width: {(passwordStrength.score / 7) * 100}%; background: {getStrengthColor(passwordStrength.strength)}"
								></div>
							</div>
							<span class="strength-label" style="color: {getStrengthColor(passwordStrength.strength)}">
								{passwordStrength.strength.charAt(0).toUpperCase() + passwordStrength.strength.slice(1)}
							</span>
						</div>
					{/if}

					<div class="input-wrapper">
						<input
							type={resetAuthMethod === 'password' && showPassword ? 'text' : 'password'}
							bind:value={confirmCredential}
							onkeydown={handleKeydown}
							placeholder={resetAuthMethod === 'pin' ? 'Confirm PIN' : 'Confirm password'}
							maxlength={resetAuthMethod === 'pin' ? 8 : 128}
							class="pin-input"
							disabled={isSettingAuth}
						/>
						<div class="input-glow"></div>
					</div>

					{#if resetError}
						<div class="pin-error">
							<AlertCircle size={14} />
							{resetError}
						</div>
					{/if}

					<NeonButton
						variant="primary"
						fullWidth
						onclick={handleSetNewAuth}
						loading={isSettingAuth}
					>
						{#if isSettingAuth}
							Setting {resetAuthMethod === 'pin' ? 'PIN' : 'Password'}...
						{:else}
							<Check size={18} />
							Set New {resetAuthMethod === 'pin' ? 'PIN' : 'Password'}
						{/if}
					</NeonButton>

					<button class="cancel-reset-btn" onclick={cancelReset} disabled={isSettingAuth}>
						Cancel and go back
					</button>
				</div>

				<p class="lock-hint">
					{resetAuthMethod === 'pin'
						? 'Your new PIN will replace the old one. Make sure to remember it.'
						: 'Your new password will replace the old one. Use a strong, unique password.'}
				</p>
			{:else}
				<!-- Normal Unlock Mode -->
				<h1 class="lock-title">
					<span class="title-char" style="--i: 0">V</span>
					<span class="title-char" style="--i: 1">E</span>
					<span class="title-char" style="--i: 2">R</span>
					<span class="title-char" style="--i: 3">T</span>
					<span class="title-char" style="--i: 4">E</span>
					<span class="title-char" style="--i: 5">X</span>
					<span class="title-spacer"></span>
					<span class="title-char dim" style="--i: 6">i</span>
					<span class="title-char dim" style="--i: 7">s</span>
					<span class="title-spacer"></span>
					<span class="title-char dim" style="--i: 8">L</span>
					<span class="title-char dim" style="--i: 9">o</span>
					<span class="title-char dim" style="--i: 10">c</span>
					<span class="title-char dim" style="--i: 11">k</span>
					<span class="title-char dim" style="--i: 12">e</span>
					<span class="title-char dim" style="--i: 13">d</span>
				</h1>
				<p class="lock-subtitle">
					{isPasswordMode ? 'Enter your password to unlock' : 'Enter your PIN to unlock'}
				</p>

				<div class="pin-form">
					<div class="input-wrapper">
						<input
							type={isPasswordMode && showPassword ? 'text' : 'password'}
							bind:value={credentialInput}
							onkeydown={handleKeydown}
							placeholder={isPasswordMode ? 'Enter password' : 'Enter PIN'}
							maxlength={isPasswordMode ? 128 : 10}
							class="pin-input"
							class:password-input={isPasswordMode}
							disabled={attempts >= MAX_ATTEMPTS}
							autofocus
						/>
						{#if isPasswordMode}
							<button class="toggle-password" onclick={toggleShowPassword} type="button">
								{#if showPassword}
									<EyeOff size={18} />
								{:else}
									<Eye size={18} />
								{/if}
							</button>
						{/if}
						<div class="input-glow"></div>
					</div>

					{#if error}
						<div class="pin-error">
							<AlertCircle size={14} />
							{error}
						</div>
					{/if}

					<NeonButton
						variant="primary"
						fullWidth
						onclick={handleUnlock}
						loading={isUnlocking}
						disabled={attempts >= MAX_ATTEMPTS}
					>
						{#if isUnlocking}
							Unlocking...
						{:else}
							<Unlock size={18} />
							Unlock
						{/if}
					</NeonButton>
				</div>

				<p class="lock-hint">
					Forgot your {isPasswordMode ? 'password' : 'PIN'}? Reach out to Aaron Stovall for support.
				</p>
			{/if}

				<!-- Inner Glow -->
				<div class="card-inner-glow"></div>
			</div>
		</div>
	</div>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════════
	   Lock Screen Container
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.lock-screen {
		position: fixed;
		inset: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		background: linear-gradient(135deg,
			var(--theme-bg-primary, #050810) 0%,
			var(--theme-bg-secondary, #0a0f1e) 50%,
			var(--theme-bg-primary, #050810) 100%
		);
		z-index: 99999;
		overflow: hidden;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Ambient Background Layer
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: absolute;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(100px);
		animation: orbFloat 20s ease-in-out infinite;
	}

	.orb-1 {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, var(--theme-racing-primary, #00f5ff) 0%, transparent 70%);
		top: -200px;
		left: -200px;
		opacity: 0.3;
	}

	.orb-2 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, var(--theme-racing-secondary, #bf00ff) 0%, transparent 70%);
		bottom: -150px;
		right: -150px;
		opacity: 0.25;
		animation-delay: -10s;
	}

	.orb-3 {
		width: 300px;
		height: 300px;
		background: radial-gradient(circle, var(--theme-accent, #00ffaa) 0%, transparent 70%);
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		opacity: 0.15;
		animation: orbPulse 8s ease-in-out infinite;
	}

	@keyframes orbFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		25% { transform: translate(50px, -30px) scale(1.1); }
		50% { transform: translate(-30px, 50px) scale(0.95); }
		75% { transform: translate(-50px, -20px) scale(1.05); }
	}

	@keyframes orbPulse {
		0%, 100% { opacity: 0.1; transform: translate(-50%, -50%) scale(1); }
		50% { opacity: 0.25; transform: translate(-50%, -50%) scale(1.3); }
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(var(--theme-primary-glow, rgba(0, 245, 255, 0.03)) 1px, transparent 1px),
			linear-gradient(90deg, var(--theme-primary-glow, rgba(0, 245, 255, 0.03)) 1px, transparent 1px);
		background-size: 60px 60px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
	}

	.scanline {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 4px;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-racing-secondary, #bf00ff) 20%,
			var(--theme-racing-primary, #00f5ff) 50%,
			var(--theme-racing-secondary, #bf00ff) 80%,
			transparent 100%
		);
		opacity: 0.4;
		animation: scanlineMove 8s linear infinite;
		box-shadow: 0 0 30px var(--theme-racing-primary, #00f5ff);
	}

	@keyframes scanlineMove {
		0% { top: -4px; }
		100% { top: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Full Window Racing Borders
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.window-racing-borders {
		position: absolute;
		inset: 0;
		pointer-events: none;
		z-index: 1;
	}

	.racing-border {
		position: absolute;
		overflow: hidden;
	}

	.racing-top, .racing-bottom {
		left: 0;
		right: 0;
		height: 2px;
	}

	.racing-left, .racing-right {
		top: 0;
		bottom: 0;
		width: 2px;
	}

	.racing-top { top: 0; }
	.racing-bottom { bottom: 0; }
	.racing-left { left: 0; }
	.racing-right { right: 0; }

	.racing-top::before, .racing-bottom::before {
		content: '';
		position: absolute;
		width: 200px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 20%,
			var(--theme-racing-primary, #00f5ff) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow: 0 0 20px var(--theme-racing-primary, #00f5ff);
		animation: raceHorizontal 4s ease-in-out infinite;
	}

	.racing-bottom::before {
		animation-delay: -2s;
		animation-direction: reverse;
	}

	.racing-top::after, .racing-bottom::after {
		content: '';
		position: absolute;
		width: 120px;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 20%,
			var(--theme-racing-secondary, #bf00ff) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow: 0 0 20px var(--theme-racing-secondary, #bf00ff);
		animation: raceHorizontal 4s ease-in-out infinite 1s;
	}

	.racing-bottom::after {
		animation-delay: -1s;
		animation-direction: reverse;
	}

	.racing-left::before, .racing-right::before {
		content: '';
		position: absolute;
		width: 100%;
		height: 200px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 20%,
			var(--theme-racing-primary, #00f5ff) 50%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow: 0 0 20px var(--theme-racing-primary, #00f5ff);
		animation: raceVertical 4s ease-in-out infinite;
	}

	.racing-right::before {
		animation-delay: -2s;
		animation-direction: reverse;
	}

	.racing-left::after, .racing-right::after {
		content: '';
		position: absolute;
		width: 100%;
		height: 120px;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 20%,
			var(--theme-racing-secondary, #bf00ff) 50%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.3)) 80%,
			transparent 100%
		);
		box-shadow: 0 0 20px var(--theme-racing-secondary, #bf00ff);
		animation: raceVertical 4s ease-in-out infinite 1s;
	}

	.racing-right::after {
		animation-delay: -1s;
		animation-direction: reverse;
	}

	@keyframes raceHorizontal {
		0% { left: -200px; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 100%; opacity: 0; }
	}

	@keyframes raceVertical {
		0% { top: -200px; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { top: 100%; opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Floating Particles
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.particles {
		position: absolute;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
	}

	.particle {
		position: absolute;
		width: var(--size);
		height: var(--size);
		left: var(--x);
		bottom: -20px;
		background: var(--theme-racing-primary, #00f5ff);
		border-radius: 50%;
		opacity: 0;
		animation: particleFloat var(--duration) ease-out infinite;
		animation-delay: var(--delay);
		box-shadow: 0 0 10px var(--theme-racing-primary, #00f5ff);
	}

	.particle:nth-child(odd) {
		background: var(--theme-racing-secondary, #bf00ff);
		box-shadow: 0 0 10px var(--theme-racing-secondary, #bf00ff);
	}

	.particle:nth-child(3n) {
		background: var(--theme-accent, #00ffaa);
		box-shadow: 0 0 10px var(--theme-accent, #00ffaa);
	}

	@keyframes particleFloat {
		0% { transform: translateY(0) scale(0); opacity: 0; }
		10% { opacity: 0.8; transform: translateY(-10vh) scale(1); }
		90% { opacity: 0.4; }
		100% { transform: translateY(-110vh) scale(0.5); opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Lock Container & Lens Flare
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.lock-container {
		position: relative;
		z-index: 10;
	}

	.lens-flare-container {
		position: absolute;
		top: 50%;
		left: 50%;
		width: 500px;
		height: 500px;
		transform: translate(-50%, -50%);
		pointer-events: none;
		animation: lensRotate 12s linear infinite;
	}

	@keyframes lensRotate {
		from { transform: translate(-50%, -50%) rotate(0deg); }
		to { transform: translate(-50%, -50%) rotate(360deg); }
	}

	.lens-flare {
		position: absolute;
		border-radius: 50%;
	}

	.flare-1 {
		width: 80px;
		height: 80px;
		top: 0;
		left: 50%;
		transform: translateX(-50%);
		background: radial-gradient(circle,
			var(--theme-racing-primary, rgba(0, 245, 255, 0.8)) 0%,
			var(--theme-racing-primary, rgba(0, 245, 255, 0.4)) 30%,
			transparent 70%
		);
		filter: blur(8px);
		animation: flarePulse 3s ease-in-out infinite;
	}

	.flare-2 {
		width: 60px;
		height: 60px;
		bottom: 30px;
		left: 30px;
		background: radial-gradient(circle,
			var(--theme-racing-secondary, rgba(191, 0, 255, 0.8)) 0%,
			var(--theme-racing-secondary, rgba(191, 0, 255, 0.4)) 30%,
			transparent 70%
		);
		filter: blur(6px);
		animation: flarePulse 3s ease-in-out infinite 1s;
	}

	.flare-3 {
		width: 50px;
		height: 50px;
		bottom: 30px;
		right: 30px;
		background: radial-gradient(circle,
			var(--theme-accent, rgba(0, 255, 170, 0.8)) 0%,
			var(--theme-accent, rgba(0, 255, 170, 0.4)) 30%,
			transparent 70%
		);
		filter: blur(5px);
		animation: flarePulse 3s ease-in-out infinite 2s;
	}

	.lens-orbit {
		position: absolute;
		inset: 20px;
		border: 1px solid transparent;
		border-top-color: var(--theme-racing-primary, rgba(0, 245, 255, 0.3));
		border-radius: 50%;
		animation: orbitSpin 8s linear infinite reverse;
	}

	.lens-orbit::before {
		content: '';
		position: absolute;
		top: -4px;
		left: 50%;
		transform: translateX(-50%);
		width: 8px;
		height: 8px;
		background: var(--theme-racing-primary, #00f5ff);
		border-radius: 50%;
		box-shadow: 0 0 20px var(--theme-racing-primary, #00f5ff);
	}

	@keyframes orbitSpin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	@keyframes flarePulse {
		0%, 100% { opacity: 0.6; transform: translateX(-50%) scale(1); }
		50% { opacity: 1; transform: translateX(-50%) scale(1.2); }
	}

	.flare-2, .flare-3 {
		animation-name: flarePulseAlt;
	}

	@keyframes flarePulseAlt {
		0%, 100% { opacity: 0.5; transform: scale(1); }
		50% { opacity: 0.9; transform: scale(1.3); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Lock Content Card
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.lock-content {
		position: relative;
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 48px;
		background: var(--theme-glass-bg, rgba(15, 20, 35, 0.9));
		border: 1px solid var(--theme-glass-border, rgba(0, 245, 255, 0.2));
		border-radius: 24px;
		box-shadow:
			0 0 80px var(--theme-primary-glow, rgba(0, 245, 255, 0.15)),
			0 0 120px var(--theme-secondary-glow, rgba(191, 0, 255, 0.1)),
			0 25px 80px rgba(0, 0, 0, 0.5);
		max-width: 420px;
		width: 100%;
		margin: 24px;
		backdrop-filter: blur(20px);
		-webkit-backdrop-filter: blur(20px);
		overflow: hidden;
	}

	/* Card Racing Borders */
	.card-racing {
		position: absolute;
		overflow: hidden;
		z-index: 5;
	}

	.card-racing-top, .card-racing-bottom {
		left: 0;
		right: 0;
		height: 2px;
	}

	.card-racing-left, .card-racing-right {
		top: 0;
		bottom: 0;
		width: 2px;
	}

	.card-racing-top { top: 0; }
	.card-racing-bottom { bottom: 0; }
	.card-racing-left { left: 0; }
	.card-racing-right { right: 0; }

	.card-racing-top::before {
		content: '';
		position: absolute;
		width: 60%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-racing-primary, #00f5ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--theme-racing-primary, #00f5ff);
		animation: cardRaceH 3s ease-in-out infinite;
	}

	.card-racing-bottom::before {
		content: '';
		position: absolute;
		width: 60%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--theme-racing-secondary, #bf00ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--theme-racing-secondary, #bf00ff);
		animation: cardRaceH 3s ease-in-out infinite reverse;
		animation-delay: -1.5s;
	}

	.card-racing-left::before {
		content: '';
		position: absolute;
		width: 100%;
		height: 60%;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-racing-secondary, #bf00ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--theme-racing-secondary, #bf00ff);
		animation: cardRaceV 3s ease-in-out infinite;
		animation-delay: -0.75s;
	}

	.card-racing-right::before {
		content: '';
		position: absolute;
		width: 100%;
		height: 60%;
		background: linear-gradient(180deg,
			transparent 0%,
			var(--theme-racing-primary, #00f5ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--theme-racing-primary, #00f5ff);
		animation: cardRaceV 3s ease-in-out infinite reverse;
		animation-delay: -2.25s;
	}

	@keyframes cardRaceH {
		0%, 100% { left: -60%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	@keyframes cardRaceV {
		0%, 100% { top: -60%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { top: 100%; }
	}

	/* Corner Accents */
	.corner-accent {
		position: absolute;
		width: 20px;
		height: 20px;
		pointer-events: none;
	}

	.corner-accent::before,
	.corner-accent::after {
		content: '';
		position: absolute;
		background: var(--theme-racing-primary, #00f5ff);
		box-shadow: 0 0 8px var(--theme-racing-primary, #00f5ff);
	}

	.top-left { top: -1px; left: -1px; }
	.top-right { top: -1px; right: -1px; }
	.bottom-left { bottom: -1px; left: -1px; }
	.bottom-right { bottom: -1px; right: -1px; }

	.top-left::before, .bottom-right::before { width: 20px; height: 2px; top: 0; left: 0; }
	.top-left::after, .bottom-right::after { width: 2px; height: 20px; top: 0; left: 0; }
	.top-right::before, .bottom-left::before { width: 20px; height: 2px; top: 0; right: 0; }
	.top-right::after, .bottom-left::after { width: 2px; height: 20px; top: 0; right: 0; }

	.bottom-left::before, .bottom-right::before { top: auto; bottom: 0; }
	.bottom-left::after, .bottom-right::after { top: auto; bottom: 0; }

	/* Inner Glow */
	.card-inner-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(
			ellipse at 50% 0%,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.1)) 0%,
			transparent 60%
		);
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Lock Icon
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.lock-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 160px;
		height: 160px;
		background: linear-gradient(135deg,
			var(--theme-primary-glow, rgba(0, 245, 255, 0.15)) 0%,
			var(--theme-secondary-glow, rgba(191, 0, 255, 0.1)) 100%
		);
		border: 1px solid var(--theme-glass-border-hover, rgba(0, 245, 255, 0.3));
		border-radius: 32px;
		margin-bottom: 24px;
	}

	.icon-pulse {
		position: absolute;
		inset: -8px;
		border: 2px solid var(--theme-racing-primary, #00f5ff);
		border-radius: 38px;
		opacity: 0;
		animation: iconPulse 2.5s ease-out infinite;
	}

	.icon-ring {
		position: absolute;
		border: 1px solid var(--theme-racing-secondary, #bf00ff);
		border-radius: 50%;
		opacity: 0;
	}

	.ring-1 {
		inset: -20px;
		animation: ringExpand 3s ease-out infinite;
	}

	.ring-2 {
		inset: -20px;
		animation: ringExpand 3s ease-out infinite 1.5s;
	}

	@keyframes iconPulse {
		0% { transform: scale(1); opacity: 0.6; }
		100% { transform: scale(1.3); opacity: 0; }
	}

	@keyframes ringExpand {
		0% { transform: scale(0.8); opacity: 0.5; }
		100% { transform: scale(1.5); opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Title & Text
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.lock-title {
		font-size: 26px;
		font-weight: 700;
		margin: 0 0 8px 0;
		text-align: center;
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
	}

	.title-char {
		display: inline-block;
		animation: charWave 3s ease-in-out infinite;
		animation-delay: calc(var(--i) * 0.1s);
		background: linear-gradient(180deg,
			var(--theme-racing-primary, #00f5ff) 0%,
			var(--theme-racing-secondary, #bf00ff) 100%
		);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		text-shadow: none;
	}

	.title-char.dim {
		background: linear-gradient(180deg,
			var(--theme-text-secondary, rgba(255, 255, 255, 0.7)) 0%,
			var(--theme-text-tertiary, rgba(255, 255, 255, 0.5)) 100%
		);
		-webkit-background-clip: text;
		background-clip: text;
	}

	.title-spacer {
		width: 8px;
	}

	@keyframes charWave {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-4px); }
	}

	.lock-subtitle {
		font-size: 14px;
		color: var(--theme-text-secondary, rgba(255, 255, 255, 0.6));
		margin: 0 0 32px 0;
		text-align: center;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   PIN Form
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.pin-form {
		display: flex;
		flex-direction: column;
		gap: 16px;
		width: 100%;
		position: relative;
		z-index: 10;
	}

	.input-wrapper {
		position: relative;
	}

	.pin-input {
		width: 100%;
		padding: 16px 20px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid var(--theme-glass-border, rgba(255, 255, 255, 0.15));
		border-radius: 12px;
		color: var(--theme-text-primary, #fff);
		font-size: 24px;
		font-family: 'JetBrains Mono', monospace;
		letter-spacing: 0.3em;
		text-align: center;
		transition: all 0.3s ease;
	}

	.pin-input:focus {
		outline: none;
		border-color: var(--theme-racing-primary, #00f5ff);
		box-shadow:
			0 0 0 3px var(--theme-primary-glow, rgba(0, 245, 255, 0.2)),
			0 0 30px var(--theme-primary-glow, rgba(0, 245, 255, 0.15));
	}

	.pin-input::placeholder {
		letter-spacing: normal;
		font-size: 16px;
		color: var(--theme-text-tertiary, rgba(255, 255, 255, 0.4));
	}

	.pin-input:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.input-glow {
		position: absolute;
		inset: -1px;
		border-radius: 12px;
		background: linear-gradient(135deg,
			var(--theme-racing-primary, #00f5ff),
			var(--theme-racing-secondary, #bf00ff)
		);
		opacity: 0;
		z-index: -1;
		transition: opacity 0.3s ease;
	}

	.pin-input:focus + .input-glow {
		opacity: 0.15;
	}

	.pin-error {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 10px 16px;
		background: var(--theme-error, rgba(255, 51, 102, 0.1));
		border: 1px solid color-mix(in srgb, var(--theme-error, #ff3366) 30%, transparent);
		border-radius: 8px;
		color: var(--theme-error, #ff3366);
		font-size: 13px;
	}

	.lock-hint {
		font-size: 12px;
		color: var(--theme-text-tertiary, rgba(255, 255, 255, 0.4));
		margin: 24px 0 0 0;
		text-align: center;
		line-height: 1.5;
		position: relative;
		z-index: 10;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Password Mode & Auth Method Selector
	   ═══════════════════════════════════════════════════════════════════════════════ */

	/* Password input adjustments */
	.pin-input.password-input {
		letter-spacing: 0.1em;
		font-size: 18px;
		padding-right: 48px;
	}

	/* Toggle password visibility button */
	.toggle-password {
		position: absolute;
		right: 12px;
		top: 50%;
		transform: translateY(-50%);
		background: transparent;
		border: none;
		color: var(--theme-text-tertiary, rgba(255, 255, 255, 0.4));
		cursor: pointer;
		padding: 4px;
		display: flex;
		align-items: center;
		justify-content: center;
		transition: color 0.2s ease;
		z-index: 2;
	}

	.toggle-password:hover {
		color: var(--theme-racing-primary, #00f5ff);
	}

	/* Auth method selector */
	.auth-method-selector {
		display: flex;
		gap: 8px;
		margin-bottom: 8px;
	}

	.method-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 12px 16px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid var(--theme-glass-border, rgba(255, 255, 255, 0.1));
		border-radius: 10px;
		color: var(--theme-text-secondary, rgba(255, 255, 255, 0.6));
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.method-btn:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.05);
		border-color: var(--theme-racing-primary, rgba(0, 245, 255, 0.3));
		color: var(--theme-text-primary, #fff);
	}

	.method-btn.active {
		background: var(--theme-primary-glow, rgba(0, 245, 255, 0.1));
		border-color: var(--theme-racing-primary, #00f5ff);
		color: var(--theme-racing-primary, #00f5ff);
		box-shadow: 0 0 20px var(--theme-primary-glow, rgba(0, 245, 255, 0.15));
	}

	.method-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* Password strength indicator */
	.password-strength {
		display: flex;
		align-items: center;
		gap: 12px;
		padding: 0 4px;
	}

	.strength-bar {
		flex: 1;
		height: 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 2px;
		overflow: hidden;
	}

	.strength-fill {
		height: 100%;
		border-radius: 2px;
		transition: width 0.3s ease, background 0.3s ease;
	}

	.strength-label {
		font-size: 12px;
		font-weight: 500;
		min-width: 50px;
		text-align: right;
	}

	/* Cancel Reset Button */
	.cancel-reset-btn {
		width: 100%;
		padding: 12px 16px;
		background: transparent;
		border: 1px solid var(--theme-glass-border, rgba(255, 255, 255, 0.15));
		border-radius: 10px;
		color: var(--theme-text-secondary, rgba(255, 255, 255, 0.6));
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.3s ease;
		margin-top: 4px;
	}

	.cancel-reset-btn:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.05);
		border-color: var(--theme-racing-secondary, #bf00ff);
		color: var(--theme-racing-secondary, #bf00ff);
	}

	.cancel-reset-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.ambient-orb,
		.scanline,
		.racing-border::before,
		.racing-border::after,
		.particle,
		.lens-flare-container,
		.lens-orbit,
		.card-racing::before,
		.icon-pulse,
		.icon-ring,
		.title-char {
			animation: none !important;
		}

		.lock-content {
			box-shadow:
				0 0 40px var(--theme-primary-glow, rgba(0, 245, 255, 0.1)),
				0 20px 60px rgba(0, 0, 0, 0.5);
		}
	}
</style>
