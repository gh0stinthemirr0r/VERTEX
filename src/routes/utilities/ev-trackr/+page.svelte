<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { open } from '@tauri-apps/plugin-shell';
	import {
		Ticket, Plus, Search, Archive, Clock, CheckCircle, X, Edit2, Trash2,
		MessageSquare, Paperclip, RefreshCw, ChevronRight, Calendar, User,
		Phone, FileText, Send, LayoutDashboard, Zap, ExternalLink, Globe,
		BookOpen, Users, Activity, Filter, Download, List, Grid3X3, AlertTriangle
	} from 'lucide-svelte';

	// Types
	interface EvTicket {
		id: string;
		ticket_number: string;
		contact_name: string;
		contact_number: string;
		title: string;
		description: string;
		status: 'open' | 'closed';
		priority?: 'low' | 'medium' | 'high' | 'urgent';
		created_at: string;
		updated_at: string;
		closed_at: string | null;
	}

	interface EvTicketUpdate {
		id: string;
		ticket_id: string;
		content: string;
		created_at: string;
	}

	interface EvAttachment {
		id: string;
		ticket_id: string;
		filename: string;
		mime_type: string;
		file_path: string;
		size: number;
		created_at: string;
	}

	interface EvTicketStats {
		total_open: number;
		total_closed: number;
		closed_this_week: number;
		created_this_week: number;
	}

	type ViewMode = 'dashboard' | 'tickets' | 'archive';
	type DisplayMode = 'grid' | 'list';
	type SortOrder = 'newest' | 'oldest' | 'priority';

	// State
	let currentView: ViewMode = $state('dashboard');
	let tickets: EvTicket[] = $state([]);
	let stats: EvTicketStats | null = $state(null);
	let loading = $state(true);
	let searchQuery = $state('');
	let displayMode: DisplayMode = $state('grid');
	let sortOrder: SortOrder = $state('newest');

	// Selected ticket details
	let selectedTicket: EvTicket | null = $state(null);
	let ticketUpdates: EvTicketUpdate[] = $state([]);
	let ticketAttachments: EvAttachment[] = $state([]);
	let loadingDetails = $state(false);

	// Create/Edit modal
	let showCreateModal = $state(false);
	let editingTicket: EvTicket | null = $state(null);
	let formTicketNumber = $state('');
	let formContactName = $state('');
	let formContactNumber = $state('');
	let formTitle = $state('');
	let formDescription = $state('');
	let formPriority: 'low' | 'medium' | 'high' | 'urgent' = $state('medium');
	let formSubmitting = $state(false);

	// Update form
	let newUpdateContent = $state('');
	let submittingUpdate = $state(false);

	// Time display
	let currentTime = $state(new Date());

	// Derived
	const activeTickets = $derived(tickets.filter(t => t.status === 'open'));
	const archivedTickets = $derived(tickets.filter(t => t.status === 'closed'));
	const highPriorityCount = $derived(activeTickets.filter(t => t.priority === 'high' || t.priority === 'urgent').length);

	const displayTickets = $derived(() => {
		let list = currentView === 'archive' ? archivedTickets : activeTickets;

		if (searchQuery) {
			const query = searchQuery.toLowerCase();
			list = list.filter(t =>
				t.ticket_number.toLowerCase().includes(query) ||
				t.contact_name.toLowerCase().includes(query) ||
				t.title.toLowerCase().includes(query)
			);
		}

		const sorted = [...list];
		switch (sortOrder) {
			case 'newest':
				return sorted.sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime());
			case 'oldest':
				return sorted.sort((a, b) => new Date(a.created_at).getTime() - new Date(b.created_at).getTime());
			case 'priority':
				const priorityOrder = { urgent: 0, high: 1, medium: 2, low: 3 };
				return sorted.sort((a, b) => (priorityOrder[a.priority || 'medium'] || 2) - (priorityOrder[b.priority || 'medium'] || 2));
			default:
				return sorted;
		}
	});

	const recentTickets = $derived(
		activeTickets
			.sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime())
			.slice(0, 5)
	);

	onMount(async () => {
		await loadData();
		const interval = setInterval(() => { currentTime = new Date(); }, 60000);
		return () => clearInterval(interval);
	});

	async function loadData() {
		loading = true;
		try {
			await Promise.all([loadTickets(), loadStats()]);
		} finally {
			loading = false;
		}
	}

	async function loadTickets() {
		try {
			tickets = await invoke<EvTicket[]>('ev_get_all_tickets');
		} catch (error) {
			console.error('Failed to load tickets:', error);
		}
	}

	async function loadStats() {
		try {
			stats = await invoke<EvTicketStats>('ev_get_ticket_stats');
		} catch (error) {
			console.error('Failed to load stats:', error);
		}
	}

	async function selectTicket(ticket: EvTicket) {
		selectedTicket = ticket;
		loadingDetails = true;
		try {
			[ticketUpdates, ticketAttachments] = await Promise.all([
				invoke<EvTicketUpdate[]>('ev_get_ticket_updates', { ticketId: ticket.id }),
				invoke<EvAttachment[]>('ev_get_ticket_attachments', { ticketId: ticket.id })
			]);
		} catch (error) {
			console.error('Failed to load ticket details:', error);
		} finally {
			loadingDetails = false;
		}
	}

	function openCreateModal() {
		editingTicket = null;
		formTicketNumber = '';
		formContactName = '';
		formContactNumber = '';
		formTitle = '';
		formDescription = '';
		formPriority = 'medium';
		showCreateModal = true;
	}

	function openEditModal(ticket: EvTicket) {
		editingTicket = ticket;
		formTicketNumber = ticket.ticket_number;
		formContactName = ticket.contact_name;
		formContactNumber = ticket.contact_number;
		formTitle = ticket.title;
		formDescription = ticket.description;
		formPriority = ticket.priority || 'medium';
		showCreateModal = true;
	}

	async function submitTicketForm() {
		if (!formTicketNumber || !formContactName || !formTitle) return;

		formSubmitting = true;
		try {
			if (editingTicket) {
				await invoke('ev_update_ticket', {
					id: editingTicket.id,
					request: {
						ticket_number: formTicketNumber,
						contact_name: formContactName,
						contact_number: formContactNumber,
						title: formTitle,
						description: formDescription
					}
				});
			} else {
				await invoke('ev_create_ticket', {
					request: {
						ticket_number: formTicketNumber,
						contact_name: formContactName,
						contact_number: formContactNumber,
						title: formTitle,
						description: formDescription
					}
				});
			}
			showCreateModal = false;
			await loadData();
		} catch (error) {
			console.error('Failed to save ticket:', error);
		} finally {
			formSubmitting = false;
		}
	}

	async function toggleTicketStatus(ticket: EvTicket) {
		const newStatus = ticket.status === 'open' ? 'closed' : 'open';
		try {
			await invoke('ev_update_ticket_status', { id: ticket.id, status: newStatus });
			await loadData();
			if (selectedTicket?.id === ticket.id) {
				selectedTicket = await invoke<EvTicket>('ev_get_ticket_by_id', { id: ticket.id }) || null;
			}
		} catch (error) {
			console.error('Failed to update ticket status:', error);
		}
	}

	async function deleteTicket(ticket: EvTicket) {
		if (!confirm(`Delete ticket ${ticket.ticket_number}?`)) return;
		try {
			await invoke('ev_delete_ticket', { id: ticket.id });
			if (selectedTicket?.id === ticket.id) {
				selectedTicket = null;
			}
			await loadData();
		} catch (error) {
			console.error('Failed to delete ticket:', error);
		}
	}

	async function submitUpdate() {
		if (!selectedTicket || !newUpdateContent.trim()) return;

		submittingUpdate = true;
		try {
			await invoke('ev_create_ticket_update', {
				ticketId: selectedTicket.id,
				content: newUpdateContent
			});
			newUpdateContent = '';
			ticketUpdates = await invoke<EvTicketUpdate[]>('ev_get_ticket_updates', { ticketId: selectedTicket.id });
		} catch (error) {
			console.error('Failed to add update:', error);
		} finally {
			submittingUpdate = false;
		}
	}

	async function deleteUpdate(updateId: string) {
		if (!selectedTicket) return;
		try {
			await invoke('ev_delete_ticket_update', { id: updateId });
			ticketUpdates = await invoke<EvTicketUpdate[]>('ev_get_ticket_updates', { ticketId: selectedTicket.id });
		} catch (error) {
			console.error('Failed to delete update:', error);
		}
	}

	async function openAttachment(attachmentId: string) {
		try {
			await invoke('ev_open_attachment', { id: attachmentId });
		} catch (error) {
			console.error('Failed to open attachment:', error);
		}
	}

	function openExternal(url: string) {
		open(url);
	}

	function formatDate(dateStr: string): string {
		return new Date(dateStr).toLocaleDateString('en-US', {
			year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit'
		});
	}

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const k = 1024;
		const sizes = ['B', 'KB', 'MB', 'GB'];
		const i = Math.floor(Math.log(bytes) / Math.log(k));
		return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
	}

	function formatTime(): string {
		return currentTime.toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', hour12: true });
	}

	function formatDateDisplay(): string {
		return currentTime.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' });
	}

	function getGreeting(): string {
		const hour = currentTime.getHours();
		if (hour < 12) return 'Good Morning';
		if (hour < 17) return 'Good Afternoon';
		return 'Good Evening';
	}

	function getPriorityColor(priority?: string): string {
		switch (priority) {
			case 'urgent': return '#ff3366';
			case 'high': return '#ff9f43';
			case 'medium': return '#00f5ff';
			case 'low': return '#00ffaa';
			default: return '#888';
		}
	}

	function setView(view: ViewMode) {
		currentView = view;
		selectedTicket = null;
	}
</script>

<div class="ev-trackr-app">
	<!-- Header -->
	<header class="app-header">
		<div class="header-left">
			<div class="logo">
				<div class="logo-icon">
					<Ticket size={24} />
				</div>
				<span class="logo-text">
					<span class="text-cyan">EV</span><span class="text-slash">/</span><span class="text-violet">TRACKR</span>
				</span>
			</div>
		</div>

		<nav class="header-nav">
			<button class="nav-btn" class:active={currentView === 'dashboard'} onclick={() => setView('dashboard')}>
				<LayoutDashboard size={18} />
				<span>Dashboard</span>
			</button>
			<button class="nav-btn featured" class:active={currentView === 'tickets'} onclick={() => setView('tickets')}>
				<Ticket size={18} />
				<span>Tickets</span>
				{#if activeTickets.length > 0}
					<span class="badge">{activeTickets.length}</span>
				{/if}
			</button>
			<button class="nav-btn" class:active={currentView === 'archive'} onclick={() => setView('archive')}>
				<Archive size={18} />
				<span>Archive</span>
			</button>
		</nav>

		<div class="header-right">
			<button class="btn-new-ticket" onclick={openCreateModal}>
				<Plus size={18} />
				<span>New Ticket</span>
			</button>
			<button class="btn-refresh" onclick={loadData} disabled={loading}>
				<RefreshCw size={16} class={loading ? 'spin' : ''} />
			</button>
		</div>
	</header>

	<!-- Main Content -->
	<main class="app-main">
		{#if currentView === 'dashboard'}
			<!-- Dashboard View -->
			<div class="dashboard-view">
				<!-- Welcome Header -->
				<div class="welcome-header">
					<div class="welcome-text">
						<span class="greeting">{getGreeting()}</span>
						<h1 class="welcome-title">
							<span class="title-main">Command</span>
							<span class="title-accent">Center</span>
						</h1>
						<p class="welcome-subtitle">Your ticket management overview at a glance</p>
					</div>
					<div class="time-display">
						<div class="time-value">{formatTime()}</div>
						<div class="time-date">{formatDateDisplay()}</div>
					</div>
				</div>

				<!-- Stats Cards -->
				{#if stats}
					<div class="stats-grid">
						<div class="stat-card cyan">
							<div class="stat-icon"><Clock size={24} /></div>
							<div class="stat-content">
								<span class="stat-value">{stats.total_open}</span>
								<span class="stat-label">Open Tickets</span>
							</div>
							<div class="stat-glow"></div>
						</div>
						<div class="stat-card green">
							<div class="stat-icon"><CheckCircle size={24} /></div>
							<div class="stat-content">
								<span class="stat-value">{stats.total_closed}</span>
								<span class="stat-label">Closed Total</span>
							</div>
							<div class="stat-glow"></div>
						</div>
						<div class="stat-card violet">
							<div class="stat-icon"><Plus size={24} /></div>
							<div class="stat-content">
								<span class="stat-value">{stats.created_this_week}</span>
								<span class="stat-label">Created This Week</span>
							</div>
							<div class="stat-glow"></div>
						</div>
						<div class="stat-card orange">
							<div class="stat-icon"><Archive size={24} /></div>
							<div class="stat-content">
								<span class="stat-value">{stats.closed_this_week}</span>
								<span class="stat-label">Closed This Week</span>
							</div>
							<div class="stat-glow"></div>
						</div>
					</div>
				{/if}

				<div class="dashboard-grid">
					<!-- Quick Actions & Recent -->
					<div class="dashboard-main">
						<!-- Quick Actions -->
						<div class="action-card glass-card">
							<div class="card-header">
								<Zap size={20} />
								<h3>Quick Actions</h3>
							</div>
							<div class="quick-actions">
								<button class="action-btn primary" onclick={openCreateModal}>
									<div class="btn-icon"><Plus size={20} /></div>
									<div class="btn-content">
										<span class="btn-label">New Ticket</span>
										<span class="btn-hint">Create a support request</span>
									</div>
									<ChevronRight size={16} class="btn-arrow" />
								</button>
								<button class="action-btn" onclick={() => setView('tickets')}>
									<div class="btn-icon"><Ticket size={20} /></div>
									<div class="btn-content">
										<span class="btn-label">View All Tickets</span>
										<span class="btn-hint">Browse your ticket queue</span>
									</div>
									<ChevronRight size={16} class="btn-arrow" />
								</button>
								<button class="action-btn" onclick={() => setView('archive')}>
									<div class="btn-icon"><Archive size={20} /></div>
									<div class="btn-content">
										<span class="btn-label">Archive</span>
										<span class="btn-hint">View closed tickets</span>
									</div>
									<ChevronRight size={16} class="btn-arrow" />
								</button>
							</div>
						</div>

						<!-- Recent Activity -->
						<div class="recent-card glass-card">
							<div class="card-header">
								<Activity size={20} />
								<h3>Recent Tickets</h3>
							</div>
							{#if recentTickets.length === 0}
								<div class="empty-recent">
									<Ticket size={32} />
									<p>No active tickets</p>
								</div>
							{:else}
								<div class="recent-list">
									{#each recentTickets as ticket}
										<button class="recent-item" onclick={() => { selectTicket(ticket); setView('tickets'); }}>
											<div class="recent-priority" style="background: {getPriorityColor(ticket.priority)}"></div>
											<div class="recent-info">
												<span class="recent-number">{ticket.ticket_number}</span>
												<span class="recent-title">{ticket.title}</span>
												<span class="recent-meta">
													<User size={12} /> {ticket.contact_name} &bull; {formatDate(ticket.created_at)}
												</span>
											</div>
											<ChevronRight size={16} />
										</button>
									{/each}
								</div>
							{/if}
						</div>
					</div>

					<!-- Sidebar -->
					<div class="dashboard-sidebar">
						<!-- External Links -->
						<div class="links-card glass-card">
							<div class="card-header">
								<Globe size={20} />
								<h3>EasyVista Links</h3>
							</div>
							<div class="external-links">
								<p class="text-slate-400 text-sm p-4">No external links configured.</p>
							</div>
						</div>

						<!-- System Status -->
						<div class="status-card glass-card">
							<div class="card-header">
								<CheckCircle size={20} />
								<h3>System Status</h3>
							</div>
							<div class="status-list">
								<div class="status-item">
									<div class="status-dot online"></div>
									<span class="status-label">EV/TRACKR</span>
									<span class="status-value">Operational</span>
								</div>
								<div class="status-item">
									<div class="status-dot online"></div>
									<span class="status-label">Local Storage</span>
									<span class="status-value">Synced</span>
								</div>
							</div>
							<div class="status-footer">Last checked: just now</div>
						</div>
					</div>
				</div>
			</div>

		{:else if currentView === 'tickets' || currentView === 'archive'}
			<!-- Tickets/Archive View -->
			<div class="tickets-view">
				<div class="view-header">
					<div class="header-info">
						<div class="header-icon">
							{#if currentView === 'archive'}<Archive size={28} />{:else}<Ticket size={28} />{/if}
						</div>
						<div>
							<h1>{currentView === 'archive' ? 'Archived Tickets' : 'Active Tickets'}</h1>
							<p>Manage and track your support requests</p>
						</div>
					</div>
					<button class="btn-new-ticket-lg" onclick={openCreateModal}>
						<Plus size={20} />
						<span>New Ticket</span>
					</button>
				</div>

				<!-- Controls Bar -->
				<div class="controls-bar">
					<div class="search-box">
						<Search size={16} />
						<input type="text" placeholder="Search tickets..." bind:value={searchQuery} />
					</div>
					<div class="controls-right">
						<select class="sort-select" bind:value={sortOrder}>
							<option value="newest">Newest First</option>
							<option value="oldest">Oldest First</option>
							<option value="priority">By Priority</option>
						</select>
						<div class="view-toggle">
							<button class="toggle-btn" class:active={displayMode === 'grid'} onclick={() => displayMode = 'grid'}>
								<Grid3X3 size={16} />
							</button>
							<button class="toggle-btn" class:active={displayMode === 'list'} onclick={() => displayMode = 'list'}>
								<List size={16} />
							</button>
						</div>
					</div>
				</div>

				<!-- Tickets Content -->
				<div class="tickets-content">
					<!-- Ticket List -->
					<div class="ticket-list-panel">
						{#if loading}
							<div class="loading-state">Loading tickets...</div>
						{:else if displayTickets().length === 0}
							<div class="empty-state">
								<Ticket size={48} />
								<h3>{searchQuery ? 'No matches found' : 'All Caught Up!'}</h3>
								<p>{searchQuery ? 'Try a different search term' : 'No tickets in this view'}</p>
							</div>
						{:else}
							<div class="tickets-grid" class:list-mode={displayMode === 'list'}>
								{#each displayTickets() as ticket}
									<button
										class="ticket-card"
										class:selected={selectedTicket?.id === ticket.id}
										onclick={() => selectTicket(ticket)}
									>
										<div class="ticket-priority" style="background: {getPriorityColor(ticket.priority)}"></div>
										<div class="ticket-header">
											<span class="ticket-number">{ticket.ticket_number}</span>
											<span class="ticket-status" class:open={ticket.status === 'open'}>
												{ticket.status === 'open' ? 'Open' : 'Closed'}
											</span>
										</div>
										<h4 class="ticket-title">{ticket.title}</h4>
										<div class="ticket-meta">
											<span><User size={12} /> {ticket.contact_name}</span>
											<span><Calendar size={12} /> {formatDate(ticket.created_at)}</span>
										</div>
									</button>
								{/each}
							</div>
							<div class="tickets-footer">
								Showing {displayTickets().length} {currentView === 'archive' ? 'archived' : 'active'} ticket{displayTickets().length !== 1 ? 's' : ''}
							</div>
						{/if}
					</div>

					<!-- Ticket Details -->
					<div class="ticket-details-panel">
						{#if selectedTicket}
							<div class="details-header">
								<div class="details-title">
									<span class="status-badge" class:open={selectedTicket.status === 'open'}>
										{selectedTicket.status === 'open' ? 'Open' : 'Closed'}
									</span>
									<h2>{selectedTicket.ticket_number}</h2>
								</div>
								<div class="details-actions">
									<button class="btn-icon" onclick={() => openEditModal(selectedTicket!)} title="Edit">
										<Edit2 size={16} />
									</button>
									<button
										class="btn-sm"
										class:btn-success={selectedTicket.status === 'open'}
										class:btn-warning={selectedTicket.status === 'closed'}
										onclick={() => toggleTicketStatus(selectedTicket!)}
									>
										{selectedTicket.status === 'open' ? 'Close' : 'Reopen'}
									</button>
									<button class="btn-icon danger" onclick={() => deleteTicket(selectedTicket!)} title="Delete">
										<Trash2 size={16} />
									</button>
								</div>
							</div>

							<div class="details-content">
								<h3 class="ticket-title-lg">{selectedTicket.title}</h3>

								<div class="contact-info">
									<div class="contact-item">
										<User size={16} />
										<span>{selectedTicket.contact_name}</span>
									</div>
									{#if selectedTicket.contact_number}
										<div class="contact-item">
											<Phone size={16} />
											<span>{selectedTicket.contact_number}</span>
										</div>
									{/if}
									<div class="contact-item">
										<Calendar size={16} />
										<span>Created: {formatDate(selectedTicket.created_at)}</span>
									</div>
									{#if selectedTicket.priority}
										<div class="contact-item priority" style="--priority-color: {getPriorityColor(selectedTicket.priority)}">
											<AlertTriangle size={16} />
											<span>{selectedTicket.priority.charAt(0).toUpperCase() + selectedTicket.priority.slice(1)} Priority</span>
										</div>
									{/if}
								</div>

								{#if selectedTicket.description}
									<div class="section">
										<h4><FileText size={16} /> Description</h4>
										<p class="description-text">{selectedTicket.description}</p>
									</div>
								{/if}

								<!-- Attachments -->
								{#if ticketAttachments.length > 0}
									<div class="section">
										<h4><Paperclip size={16} /> Attachments ({ticketAttachments.length})</h4>
										<div class="attachments-list">
											{#each ticketAttachments as attachment}
												<button class="attachment-item" onclick={() => openAttachment(attachment.id)}>
													<Paperclip size={14} />
													<span class="filename">{attachment.filename}</span>
													<span class="filesize">{formatBytes(attachment.size)}</span>
												</button>
											{/each}
										</div>
									</div>
								{/if}

								<!-- Updates -->
								<div class="section">
									<h4><MessageSquare size={16} /> Updates ({ticketUpdates.length})</h4>
									<div class="update-form">
										<textarea
											placeholder="Add an update..."
											bind:value={newUpdateContent}
											rows="3"
										></textarea>
										<button
											class="btn-primary btn-sm"
											disabled={!newUpdateContent.trim() || submittingUpdate}
											onclick={submitUpdate}
										>
											<Send size={14} />
											Post Update
										</button>
									</div>
									<div class="updates-list">
										{#each ticketUpdates as update}
											<div class="update-item">
												<div class="update-header">
													<span class="update-date">{formatDate(update.created_at)}</span>
													<button class="delete-update" onclick={() => deleteUpdate(update.id)}>
														<X size={12} />
													</button>
												</div>
												<p class="update-content">{update.content}</p>
											</div>
										{/each}
									</div>
								</div>
							</div>
						{:else}
							<div class="no-selection">
								<Ticket size={48} />
								<p>Select a ticket to view details</p>
							</div>
						{/if}
					</div>
				</div>
			</div>
		{/if}
	</main>

	<!-- Footer -->
	<footer class="app-footer">
		<div class="footer-left">
			<span class="status-dot" class:online={stats?.total_open !== undefined}></span>
			<span>{stats ? `${stats.total_open} open, ${stats.total_closed} closed` : 'Loading...'}</span>
		</div>
		<div class="footer-center">
			<Ticket size={14} />
			<span>EV/TRACKR v1.0</span>
		</div>
		<div class="footer-right">
			{#if highPriorityCount > 0}
				<AlertTriangle size={14} />
				<span class="text-warning">{highPriorityCount} high priority</span>
			{/if}
		</div>
	</footer>
</div>

<!-- Create/Edit Modal -->
{#if showCreateModal}
	<div class="modal-overlay" onclick={() => showCreateModal = false}>
		<div class="modal" onclick={(e) => e.stopPropagation()}>
			<div class="modal-header">
				<h3>{editingTicket ? 'Edit Ticket' : 'New Ticket'}</h3>
				<button class="modal-close" onclick={() => showCreateModal = false}>
					<X size={20} />
				</button>
			</div>
			<div class="modal-body">
				<div class="form-group">
					<label>Ticket Number *</label>
					<input type="text" bind:value={formTicketNumber} placeholder="e.g., INC123456" />
				</div>
				<div class="form-row">
					<div class="form-group">
						<label>Contact Name *</label>
						<input type="text" bind:value={formContactName} placeholder="John Doe" />
					</div>
					<div class="form-group">
						<label>Contact Number</label>
						<input type="text" bind:value={formContactNumber} placeholder="+1 234 567 890" />
					</div>
				</div>
				<div class="form-group">
					<label>Title *</label>
					<input type="text" bind:value={formTitle} placeholder="Brief description of the issue" />
				</div>
				<div class="form-group">
					<label>Priority</label>
					<select bind:value={formPriority}>
						<option value="low">Low</option>
						<option value="medium">Medium</option>
						<option value="high">High</option>
						<option value="urgent">Urgent</option>
					</select>
				</div>
				<div class="form-group">
					<label>Description</label>
					<textarea bind:value={formDescription} rows="4" placeholder="Detailed description..."></textarea>
				</div>
			</div>
			<div class="modal-footer">
				<button class="btn-ghost" onclick={() => showCreateModal = false}>Cancel</button>
				<button
					class="btn-primary"
					disabled={!formTicketNumber || !formContactName || !formTitle || formSubmitting}
					onclick={submitTicketForm}
				>
					{formSubmitting ? 'Saving...' : (editingTicket ? 'Save Changes' : 'Create Ticket')}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.ev-trackr-app {
		display: flex;
		flex-direction: column;
		height: 100%;
		background: linear-gradient(180deg, #0a0a0f 0%, #12121a 100%);
		color: #e0e0e0;
	}

	/* Header */
	.app-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-bottom: 1px solid rgba(0, 245, 255, 0.2);
	}

	.logo { display: flex; align-items: center; gap: 0.75rem; }
	.logo-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: linear-gradient(135deg, rgba(0, 245, 255, 0.2), rgba(168, 85, 247, 0.1));
		border-radius: 10px;
		color: #00f5ff;
	}
	.logo-text { font-size: 1.5rem; font-weight: 700; letter-spacing: 0.1em; }
	.text-cyan { color: #00f5ff; text-shadow: 0 0 10px rgba(0, 245, 255, 0.5); }
	.text-slash { color: #666; margin: 0 2px; }
	.text-violet { color: #a855f7; text-shadow: 0 0 10px rgba(168, 85, 247, 0.5); }

	.header-nav { display: flex; gap: 0.5rem; }

	.nav-btn {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		color: #888;
		font-size: 0.875rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.nav-btn:hover { color: #00f5ff; background: rgba(0, 245, 255, 0.08); }
	.nav-btn.active { color: #00f5ff; border-color: #00f5ff; background: rgba(0, 245, 255, 0.1); }
	.nav-btn.featured:hover, .nav-btn.featured.active { color: #a855f7; border-color: #a855f7; background: rgba(168, 85, 247, 0.1); }
	.nav-btn .badge { padding: 2px 6px; font-size: 0.625rem; background: rgba(0, 245, 255, 0.2); border-radius: 10px; }

	.header-right { display: flex; align-items: center; gap: 0.5rem; }

	.btn-new-ticket {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: linear-gradient(135deg, #00f5ff, #a855f7);
		border: none;
		border-radius: 8px;
		color: #0a0a0f;
		font-size: 0.875rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-new-ticket:hover { box-shadow: 0 0 20px rgba(0, 245, 255, 0.4); transform: translateY(-1px); }

	.btn-refresh {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: transparent;
		border: 1px solid #444;
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-refresh:hover { color: #00f5ff; border-color: #00f5ff; }

	/* Main */
	.app-main { flex: 1; overflow-y: auto; padding: 1.5rem; }

	/* Dashboard View */
	.welcome-header {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		margin-bottom: 1.5rem;
		padding-bottom: 1.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.greeting { font-size: 0.875rem; font-weight: 500; text-transform: uppercase; letter-spacing: 0.15em; color: #00f5ff; }
	.welcome-title { display: flex; align-items: baseline; gap: 0.5rem; font-size: 2.25rem; font-weight: 700; margin: 0.5rem 0; }
	.title-main { color: #fff; }
	.title-accent { background: linear-gradient(135deg, #00f5ff, #a855f7); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }
	.welcome-subtitle { color: #888; font-size: 0.9375rem; margin: 0; }

	.time-display {
		text-align: right;
		padding: 1rem 1.5rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
	}

	.time-value { font-size: 1.5rem; font-weight: 600; font-family: monospace; color: #fff; letter-spacing: 0.05em; }
	.time-date { font-size: 0.8125rem; color: #888; margin-top: 0.25rem; }

	/* Stats Grid */
	.stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 1rem; margin-bottom: 1.5rem; }

	.stat-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.25rem;
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		overflow: hidden;
	}

	.stat-card.cyan .stat-icon { background: rgba(0, 245, 255, 0.15); color: #00f5ff; }
	.stat-card.green .stat-icon { background: rgba(0, 255, 170, 0.15); color: #00ffaa; }
	.stat-card.violet .stat-icon { background: rgba(168, 85, 247, 0.15); color: #a855f7; }
	.stat-card.orange .stat-icon { background: rgba(255, 170, 0, 0.15); color: #ffaa00; }

	.stat-icon { display: flex; align-items: center; justify-content: center; width: 48px; height: 48px; border-radius: 10px; }
	.stat-content { display: flex; flex-direction: column; }
	.stat-value { font-size: 1.75rem; font-weight: 700; color: #fff; }
	.stat-label { font-size: 0.75rem; color: #888; }
	.stat-glow { position: absolute; top: 0; right: 0; width: 100px; height: 100px; border-radius: 50%; filter: blur(40px); opacity: 0.3; }
	.stat-card.cyan .stat-glow { background: #00f5ff; }
	.stat-card.green .stat-glow { background: #00ffaa; }
	.stat-card.violet .stat-glow { background: #a855f7; }
	.stat-card.orange .stat-glow { background: #ffaa00; }

	/* Dashboard Grid */
	.dashboard-grid { display: grid; grid-template-columns: 1fr 380px; gap: 1.5rem; }
	.dashboard-main { display: flex; flex-direction: column; gap: 1.5rem; }
	.dashboard-sidebar { display: flex; flex-direction: column; gap: 1rem; }

	/* Glass Card */
	.glass-card {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 1.25rem;
	}

	.card-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1rem; color: #00f5ff; }
	.card-header h3 { font-size: 1rem; font-weight: 600; color: #fff; margin: 0; }

	/* Quick Actions */
	.quick-actions { display: flex; flex-direction: column; gap: 0.5rem; }

	.action-btn {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.875rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.action-btn:hover { background: rgba(255, 255, 255, 0.05); border-color: rgba(255, 255, 255, 0.2); transform: translateX(4px); }
	.action-btn.primary { background: linear-gradient(135deg, rgba(0, 245, 255, 0.1), rgba(168, 85, 247, 0.05)); border-color: rgba(0, 245, 255, 0.3); }
	.action-btn.primary:hover { border-color: #00f5ff; box-shadow: 0 0 15px rgba(0, 245, 255, 0.2); }

	.action-btn .btn-icon { width: 36px; height: 36px; display: flex; align-items: center; justify-content: center; background: rgba(255, 255, 255, 0.05); border-radius: 8px; color: #888; }
	.action-btn.primary .btn-icon { background: linear-gradient(135deg, #00f5ff, #a855f7); color: #0a0a0f; }
	.action-btn .btn-content { flex: 1; }
	.action-btn .btn-label { display: block; font-size: 0.9375rem; font-weight: 500; color: #fff; }
	.action-btn .btn-hint { display: block; font-size: 0.75rem; color: #888; }
	.action-btn :global(.btn-arrow) { color: #666; opacity: 0; transform: translateX(-8px); transition: all 0.2s; }
	.action-btn:hover :global(.btn-arrow) { opacity: 1; transform: translateX(0); }

	/* Recent Activity */
	.recent-list { display: flex; flex-direction: column; gap: 0.5rem; }

	.recent-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 8px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.recent-item:hover { background: rgba(255, 255, 255, 0.03); border-color: rgba(255, 255, 255, 0.1); }

	.recent-priority { width: 4px; height: 32px; border-radius: 2px; flex-shrink: 0; }
	.recent-info { flex: 1; min-width: 0; }
	.recent-number { display: block; font-size: 0.75rem; color: #00f5ff; font-weight: 600; }
	.recent-title { display: block; font-size: 0.875rem; color: #fff; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.recent-meta { display: flex; align-items: center; gap: 0.5rem; font-size: 0.75rem; color: #666; margin-top: 0.25rem; }
	.recent-item :global(svg:last-child) { color: #666; }

	.empty-recent { padding: 2rem; text-align: center; color: #666; }
	.empty-recent p { margin-top: 0.5rem; }

	/* External Links */
	.external-links { display: flex; flex-direction: column; gap: 0.5rem; }

	.external-link {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem;
		background: transparent;
		border: none;
		border-radius: 8px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
	}

	.external-link:hover { background: rgba(168, 85, 247, 0.1); }

	.link-icon { display: flex; align-items: center; justify-content: center; width: 36px; height: 36px; background: rgba(168, 85, 247, 0.15); border-radius: 8px; color: #a855f7; }
	.link-info { flex: 1; }
	.link-title { display: block; font-size: 0.875rem; color: #fff; }
	.link-desc { display: block; font-size: 0.75rem; color: #888; }
	.external-link :global(svg:last-child) { color: #666; opacity: 0; transition: opacity 0.2s; }
	.external-link:hover :global(svg:last-child) { opacity: 1; }

	/* Status Card */
	.status-list { display: flex; flex-direction: column; gap: 0.5rem; }

	.status-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.5rem 0;
	}

	.status-dot { width: 8px; height: 8px; border-radius: 50%; background: #666; }
	.status-dot.online { background: #00ffaa; box-shadow: 0 0 8px rgba(0, 255, 170, 0.5); animation: pulse 2s ease-in-out infinite; }
	@keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.6; } }
	.status-label { flex: 1; font-size: 0.875rem; color: #888; }
	.status-value { font-size: 0.75rem; font-weight: 500; color: #00ffaa; text-transform: uppercase; }
	.status-footer { margin-top: 0.75rem; padding-top: 0.75rem; border-top: 1px solid rgba(255, 255, 255, 0.1); font-size: 0.75rem; color: #666; }

	/* Tickets View */
	.tickets-view { display: flex; flex-direction: column; height: 100%; }

	.view-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1.5rem;
	}

	.header-info { display: flex; align-items: center; gap: 1rem; }
	.header-icon { display: flex; align-items: center; justify-content: center; width: 56px; height: 56px; background: linear-gradient(135deg, rgba(0, 245, 255, 0.2), rgba(168, 85, 247, 0.1)); border-radius: 14px; color: #00f5ff; }
	.view-header h1 { font-size: 1.75rem; margin: 0 0 0.25rem 0; color: #fff; }
	.view-header p { font-size: 0.875rem; color: #888; margin: 0; }

	.btn-new-ticket-lg {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.5rem;
		background: linear-gradient(135deg, #00f5ff, #a855f7);
		border: none;
		border-radius: 10px;
		color: #0a0a0f;
		font-size: 0.9375rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-new-ticket-lg:hover { box-shadow: 0 0 25px rgba(0, 245, 255, 0.4), 0 10px 30px rgba(168, 85, 247, 0.3); transform: translateY(-2px); }

	/* Controls Bar */
	.controls-bar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		margin-bottom: 1rem;
		padding: 0.75rem 1rem;
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 10px;
	}

	.search-box {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex: 1;
		max-width: 300px;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
	}

	.search-box :global(svg) { color: #666; flex-shrink: 0; }
	.search-box input { flex: 1; background: transparent; border: none; color: #fff; font-size: 0.875rem; }
	.search-box input::placeholder { color: #666; }
	.search-box input:focus { outline: none; }

	.controls-right { display: flex; align-items: center; gap: 0.75rem; }

	.sort-select {
		padding: 0.5rem 1rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #fff;
		font-size: 0.8125rem;
		cursor: pointer;
	}

	.view-toggle { display: flex; background: rgba(255, 255, 255, 0.05); border-radius: 6px; padding: 2px; }

	.toggle-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: #666;
		cursor: pointer;
		transition: all 0.2s;
	}

	.toggle-btn:hover { color: #fff; }
	.toggle-btn.active { background: rgba(0, 245, 255, 0.15); color: #00f5ff; }

	/* Tickets Content */
	.tickets-content { display: grid; grid-template-columns: 1fr 450px; gap: 1rem; flex: 1; min-height: 0; }

	.ticket-list-panel, .ticket-details-panel {
		background: rgba(18, 18, 26, 0.9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		overflow: hidden;
		display: flex;
		flex-direction: column;
	}

	.ticket-list-panel { overflow-y: auto; padding: 0.75rem; }

	.tickets-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 0.75rem; }
	.tickets-grid.list-mode { grid-template-columns: 1fr; }

	.ticket-card {
		position: relative;
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 10px;
		cursor: pointer;
		text-align: left;
		transition: all 0.2s;
		overflow: hidden;
	}

	.ticket-card:hover { background: rgba(255, 255, 255, 0.05); border-color: rgba(0, 245, 255, 0.3); }
	.ticket-card.selected { background: rgba(0, 245, 255, 0.1); border-color: rgba(0, 245, 255, 0.4); }

	.ticket-priority { position: absolute; top: 0; left: 0; width: 4px; height: 100%; }
	.ticket-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.ticket-number { font-size: 0.75rem; color: #00f5ff; font-weight: 600; }
	.ticket-status { font-size: 0.625rem; padding: 2px 8px; border-radius: 4px; background: rgba(107, 114, 128, 0.2); color: #888; }
	.ticket-status.open { background: rgba(0, 245, 255, 0.15); color: #00f5ff; }
	.ticket-title { font-size: 0.9375rem; font-weight: 500; color: #fff; margin: 0 0 0.5rem 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.ticket-meta { display: flex; gap: 1rem; font-size: 0.75rem; color: #666; }
	.ticket-meta span { display: flex; align-items: center; gap: 0.25rem; }

	.tickets-footer { padding: 0.75rem; text-align: center; font-size: 0.8125rem; color: #666; border-top: 1px solid rgba(255, 255, 255, 0.1); }

	/* Ticket Details */
	.details-header { display: flex; justify-content: space-between; align-items: center; padding: 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.1); }
	.details-title { display: flex; align-items: center; gap: 0.75rem; }
	.details-title h2 { font-size: 1.25rem; font-weight: 600; color: #fff; margin: 0; }
	.status-badge { padding: 4px 12px; font-size: 0.75rem; font-weight: 500; border-radius: 6px; background: rgba(107, 114, 128, 0.2); color: #888; }
	.status-badge.open { background: rgba(0, 245, 255, 0.15); color: #00f5ff; }
	.details-actions { display: flex; gap: 0.5rem; }

	.details-content { flex: 1; overflow-y: auto; padding: 1rem; }

	.ticket-title-lg { font-size: 1.125rem; font-weight: 600; color: #fff; margin: 0 0 1rem 0; }

	.contact-info {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		margin-bottom: 1.5rem;
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.02);
		border-radius: 8px;
	}

	.contact-item { display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem; color: #888; }
	.contact-item :global(svg) { color: #00f5ff; }
	.contact-item.priority { color: var(--priority-color); }
	.contact-item.priority :global(svg) { color: var(--priority-color); }

	.section { margin-bottom: 1.5rem; }
	.section h4 { display: flex; align-items: center; gap: 0.5rem; font-size: 0.875rem; font-weight: 600; color: #fff; margin: 0 0 0.75rem 0; }
	.section h4 :global(svg) { color: #00f5ff; }
	.description-text { font-size: 0.875rem; color: #888; line-height: 1.6; white-space: pre-wrap; margin: 0; }

	.attachments-list { display: flex; flex-wrap: wrap; gap: 0.5rem; }

	.attachment-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		cursor: pointer;
		transition: all 0.2s;
	}

	.attachment-item:hover { background: rgba(0, 245, 255, 0.1); border-color: rgba(0, 245, 255, 0.3); }
	.attachment-item :global(svg) { color: #00f5ff; }
	.filename { font-size: 0.8125rem; color: #fff; }
	.filesize { font-size: 0.75rem; color: #666; }

	.update-form { margin-bottom: 1rem; }

	.update-form textarea {
		width: 100%;
		padding: 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: #fff;
		font-size: 0.875rem;
		resize: vertical;
		margin-bottom: 0.5rem;
	}

	.update-form textarea:focus { outline: none; border-color: rgba(0, 245, 255, 0.5); }

	.updates-list { display: flex; flex-direction: column; gap: 0.5rem; }

	.update-item { padding: 0.75rem; background: rgba(255, 255, 255, 0.02); border-radius: 6px; }
	.update-header { display: flex; justify-content: space-between; align-items: center; margin-bottom: 0.5rem; }
	.update-date { font-size: 0.75rem; color: #666; }
	.delete-update { padding: 0.25rem; background: transparent; border: none; color: #666; cursor: pointer; opacity: 0; transition: opacity 0.2s; }
	.update-item:hover .delete-update { opacity: 1; }
	.delete-update:hover { color: #ff3366; }
	.update-content { font-size: 0.875rem; color: #888; line-height: 1.5; white-space: pre-wrap; margin: 0; }

	.no-selection { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; color: #666; }
	.no-selection p { margin-top: 0.75rem; }

	.loading-state, .empty-state { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; color: #666; padding: 3rem; }
	.empty-state h3 { margin: 1rem 0 0.5rem 0; color: #888; }
	.empty-state p { margin: 0; }

	/* Buttons */
	.btn-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-icon:hover { background: rgba(255, 255, 255, 0.05); color: #00f5ff; }
	.btn-icon.danger:hover { color: #ff3366; border-color: rgba(255, 51, 102, 0.3); }

	.btn-sm {
		padding: 0.375rem 0.75rem;
		font-size: 0.75rem;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		background: transparent;
		color: #888;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-sm.btn-success { background: rgba(0, 255, 170, 0.15); border-color: rgba(0, 255, 170, 0.3); color: #00ffaa; }
	.btn-sm.btn-warning { background: rgba(255, 170, 0, 0.15); border-color: rgba(255, 170, 0, 0.3); color: #ffaa00; }

	.btn-primary {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 245, 255, 0.15);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: 6px;
		color: #00f5ff;
		font-size: 0.8125rem;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-primary:hover { background: rgba(0, 245, 255, 0.25); }
	.btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }

	.btn-ghost {
		padding: 0.5rem 1rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #888;
		font-size: 0.8125rem;
		cursor: pointer;
		transition: all 0.2s;
	}

	.btn-ghost:hover { border-color: rgba(255, 255, 255, 0.2); color: #fff; }

	/* Footer */
	.app-footer {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 1.5rem;
		background: rgba(18, 18, 26, 0.95);
		border-top: 1px solid rgba(0, 245, 255, 0.1);
		font-size: 0.75rem;
		color: #888;
	}

	.footer-left, .footer-center, .footer-right { display: flex; align-items: center; gap: 0.5rem; }
	.text-warning { color: #ff9f43; }

	/* Modal */
	.modal-overlay {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.8);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 1000;
	}

	.modal {
		width: 100%;
		max-width: 500px;
		background: #1a1a24;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
	}

	.modal-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.modal-header h3 { font-size: 1.125rem; font-weight: 600; color: #fff; margin: 0; }

	.modal-close {
		padding: 0.25rem;
		background: transparent;
		border: none;
		color: #666;
		cursor: pointer;
	}

	.modal-close:hover { color: #fff; }

	.modal-body { padding: 1.25rem; }
	.modal-footer { display: flex; justify-content: flex-end; gap: 0.75rem; padding: 1rem 1.25rem; border-top: 1px solid rgba(255, 255, 255, 0.1); }

	.form-group { margin-bottom: 1rem; }
	.form-group label { display: block; font-size: 0.8125rem; font-weight: 500; color: #888; margin-bottom: 0.375rem; }

	.form-group input,
	.form-group textarea,
	.form-group select {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: #fff;
		font-size: 0.875rem;
	}

	.form-group input:focus,
	.form-group textarea:focus,
	.form-group select:focus {
		outline: none;
		border-color: rgba(0, 245, 255, 0.5);
	}

	.form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; }

	/* Utilities */
	:global(.spin) { animation: spin 1s linear infinite; }
	@keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }

	/* Responsive */
	@media (max-width: 1200px) {
		.stats-grid { grid-template-columns: repeat(2, 1fr); }
		.dashboard-grid { grid-template-columns: 1fr; }
		.tickets-content { grid-template-columns: 1fr; }
	}

	@media (max-width: 768px) {
		.header-nav { display: none; }
		.stats-grid { grid-template-columns: 1fr; }
		.welcome-header { flex-direction: column; gap: 1rem; }
		.time-display { text-align: left; }
	}
</style>
