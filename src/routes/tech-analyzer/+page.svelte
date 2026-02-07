<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { fade, fly, scale, slide } from 'svelte/transition';
    import { cubicOut, elasticOut, backOut } from 'svelte/easing';
    import {
        Upload, FileArchive, Shield, Activity, Heart, CheckCircle,
        AlertTriangle, AlertCircle, Info, ChevronDown, ChevronRight,
        Download, Trash2, GitCompare, RefreshCw, Clock, Server,
        Cpu, HardDrive, Network, FileText, Settings, X, Zap,
        BarChart3, AlertOctagon, Flame, Sparkles, Terminal, BarChart2,
        Copy, Fan, Thermometer, Users, MinusCircle, XCircle, Eye,
        Layers, Database, Wifi, Lock, Unlock
    } from 'lucide-svelte';
    import { techAnalyzerApi, formatFileSize, groupFindingsBySeverity, type UploadProgress } from '$lib/api/techanalyzer-api';
    import type {
        SessionSummary, TechAnalysisSession, TechFinding, Severity,
        TechAnalysisScore, FindingsSummary, ComparisonResult
    } from '$lib/types/techanalyzer';
    import { severityColor, gradeColor, categoryDisplayName } from '$lib/types/techanalyzer';

    // State
    let sessions: SessionSummary[] = [];
    let selectedSession: TechAnalysisSession | null = null;
    let findings: TechFinding[] = [];
    let loading = false;
    let uploading = false;
    let analyzing = false;
    let error: string | null = null;
    let activeTab: 'upload' | 'sessions' | 'analysis' | 'compare' = 'upload';
    // Layout now shows all sections in overview - no sub-tabs needed

    // Upload state
    let dragOver = false;
    let uploadProgress = 0;
    let uploadPhase: 'idle' | 'uploading' | 'processing' | 'analyzing' = 'idle';
    let uploadedBytes = 0;
    let totalBytes = 0;

    // Filter state
    let severityFilter: Severity | 'all' = 'all';
    let searchQuery = '';
    let expandedFindings: Set<string> = new Set();

    // Pagination state
    let currentPage = 1;
    const pageSize = 50;
    let selectedFinding: TechFinding | null = null;
    $: totalPages = Math.ceil(filteredFindings.length / pageSize);
    $: paginatedFindings = filteredFindings.slice((currentPage - 1) * pageSize, currentPage * pageSize);

    // Reset to page 1 when filter changes
    $: if (severityFilter || searchQuery) {
        currentPage = 1;
    }

    // Compare state
    let compareBaseline: string = '';
    let compareTarget: string = '';
    let comparisonResult: ComparisonResult | null = null;
    let comparing = false;

    // Animation state
    let mounted = false;
    let pulseInterval: ReturnType<typeof setInterval>;
    let particles: Array<{id: number, x: number, y: number, size: number, speed: number, opacity: number}> = [];
    let mouseX = 0;
    let mouseY = 0;
    let glowIntensity = 0;

    // Lifecycle
    onMount(async () => {
        mounted = true;
        await loadSessions();
        
        // Initialize floating particles
        initParticles();
        
        // Mouse tracking for interactive effects
        window.addEventListener('mousemove', handleMouseMove);

        // Start pulse animation for active elements
        pulseInterval = setInterval(() => {
            glowIntensity = (glowIntensity + 1) % 100;
        }, 50);
    });

    onDestroy(() => {
        if (pulseInterval) clearInterval(pulseInterval);
        window.removeEventListener('mousemove', handleMouseMove);
    });

    function initParticles() {
        particles = Array.from({ length: 50 }, (_, i) => ({
            id: i,
            x: Math.random() * 100,
            y: Math.random() * 100,
            size: Math.random() * 4 + 1,
            speed: Math.random() * 0.5 + 0.1,
            opacity: Math.random() * 0.5 + 0.1
        }));
    }

    function handleMouseMove(e: MouseEvent) {
        mouseX = e.clientX;
        mouseY = e.clientY;
    }

    // API Functions
    async function loadSessions() {
        loading = true;
        error = null;
        try {
            const response = await techAnalyzerApi.listSessions({ limit: 50 });
            sessions = response.sessions;
        } catch (e) {
            error = e instanceof Error ? e.message : 'Failed to load sessions';
        } finally {
            loading = false;
        }
    }

    async function loadSession(sessionId: string) {
        loading = true;
        error = null;
        try {
            selectedSession = await techAnalyzerApi.getSession(sessionId);
            const findingsResponse = await techAnalyzerApi.getFindings(sessionId);
            findings = findingsResponse.findings;
            activeTab = 'analysis';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Failed to load session';
        } finally {
            loading = false;
        }
    }

    async function handleFileUpload(file: File) {
        if (!file.name.endsWith('.tgz') && !file.name.endsWith('.tar.gz')) {
            error = 'Please upload a .tgz or .tar.gz file';
            return;
        }

        uploading = true;
        uploadPhase = 'uploading';
        uploadProgress = 0;
        uploadedBytes = 0;
        totalBytes = file.size;
        error = null;

        try {
            const response = await techAnalyzerApi.uploadAndAnalyze(file, (progress) => {
                uploadPhase = progress.phase;
                uploadProgress = progress.percent;
                uploadedBytes = progress.bytesUploaded || 0;
                totalBytes = progress.totalBytes || file.size;
            });

            uploadPhase = 'analyzing';
            analyzing = true;

            const session = await techAnalyzerApi.waitForCompletion(
                response.session_id,
                (s) => {
                    uploadProgress = getProgressPercent(s.status);
                }
            );

            selectedSession = session;
            const findingsResponse = await techAnalyzerApi.getFindings(response.session_id);
            findings = findingsResponse.findings;
            await loadSessions();
            activeTab = 'analysis';
        } catch (e) {
            error = e instanceof Error ? e.message : 'Upload failed';
        } finally {
            uploading = false;
            analyzing = false;
            uploadPhase = 'idle';
            uploadProgress = 0;
            uploadedBytes = 0;
            totalBytes = 0;
        }
    }

    async function deleteSession(sessionId: string, event?: MouseEvent) {
        if (event) event.stopPropagation();

        try {
            await techAnalyzerApi.deleteSession(sessionId);
            await loadSessions();
            if (selectedSession?.session_id === sessionId) {
                selectedSession = null;
                findings = [];
                activeTab = 'sessions';
            }
        } catch (e) {
            error = e instanceof Error ? e.message : 'Delete failed';
        }
    }

    async function downloadReport(format: 'html' | 'csv' | 'xlsx' | 'pdf') {
        if (!selectedSession) return;

        try {
            await techAnalyzerApi.downloadReportFile(selectedSession.session_id, format);
        } catch (e) {
            error = e instanceof Error ? e.message : 'Download failed';
        }
    }

    async function runComparison() {
        if (!compareBaseline || !compareTarget) {
            error = 'Please select both baseline and comparison sessions';
            return;
        }

        comparing = true;
        error = null;

        try {
            const response = await techAnalyzerApi.compare(compareBaseline, compareTarget);
            comparisonResult = response.comparison;
        } catch (e) {
            error = e instanceof Error ? e.message : 'Comparison failed';
        } finally {
            comparing = false;
        }
    }

    // Helper Functions
    function getProgressPercent(status: string): number {
        const normalizedStatus = status.toLowerCase();
        const stages: Record<string, number> = {
            pending: 5,
            extracting: 25,
            parsing: 50,
            analyzing: 75,
            scoring: 90,
            completed: 100,
            failed: 0,
        };
        return stages[normalizedStatus] || 0;
    }

    function handleDrop(e: DragEvent) {
        e.preventDefault();
        dragOver = false;
        const file = e.dataTransfer?.files[0];
        if (file) handleFileUpload(file);
    }

    function handleFileInput(e: Event) {
        const input = e.target as HTMLInputElement;
        const file = input.files?.[0];
        if (file) handleFileUpload(file);
    }

    function toggleFinding(id: string) {
        if (expandedFindings.has(id)) {
            expandedFindings.delete(id);
        } else {
            expandedFindings.add(id);
        }
        expandedFindings = expandedFindings;
    }

    function getGrade(score: number): 'A' | 'B' | 'C' | 'D' | 'F' {
        if (score >= 90) return 'A';
        if (score >= 80) return 'B';
        if (score >= 70) return 'C';
        if (score >= 60) return 'D';
        return 'F';
    }

    function getScoreGradient(score: number): string {
        if (score >= 90) return 'var(--neon-green)';
        if (score >= 80) return 'var(--neon-cyan)';
        if (score >= 70) return 'var(--neon-yellow)';
        if (score >= 60) return 'var(--neon-orange)';
        return 'var(--neon-red)';
    }

    function getSeverityIcon(severity: string) {
        switch (severity) {
            case 'critical': return AlertOctagon;
            case 'high': return Flame;
            case 'medium': return AlertTriangle;
            case 'low': return Info;
            default: return Sparkles;
        }
    }

    $: filteredFindings = findings.filter(f => {
        if (severityFilter !== 'all' && f.severity !== severityFilter) return false;
        if (searchQuery && !f.title.toLowerCase().includes(searchQuery.toLowerCase()) &&
            !f.description.toLowerCase().includes(searchQuery.toLowerCase())) return false;
        return true;
    });

    $: groupedFindings = groupFindingsBySeverity(filteredFindings);
    $: totalFindingsCount = findings.length;
    $: criticalCount = findings.filter(f => f.severity === 'critical').length;
    $: highCount = findings.filter(f => f.severity === 'high').length;
</script>

<svelte:head>
    <title>Tech Analyzer | CNTRL</title>
</svelte:head>

<div class="tech-analyzer" class:mounted>
    <!-- Advanced Animated Background -->
    <div class="bg-layer">
        <div class="bg-grid"></div>
        <div class="bg-scanlines"></div>
        <div class="bg-noise"></div>
        
        <!-- Floating Particles -->
        {#each particles as particle (particle.id)}
            <div 
                class="particle"
                style="
                    left: {particle.x}%;
                    top: {particle.y}%;
                    width: {particle.size}px;
                    height: {particle.size}px;
                    opacity: {particle.opacity};
                    animation-duration: {20 / particle.speed}s;
                "
            ></div>
        {/each}
        
        <!-- Aurora Glow Effects -->
        <div class="aurora aurora-1"></div>
        <div class="aurora aurora-2"></div>
        <div class="aurora aurora-3"></div>
        
        <!-- Holographic Rings -->
        <div class="holo-ring holo-ring-1"></div>
        <div class="holo-ring holo-ring-2"></div>
        <div class="holo-ring holo-ring-3"></div>
    </div>

    <!-- Cyberpunk Header -->
    <header class="page-header">
        <div class="header-glow"></div>
        <div class="header-content">
            <div class="title-section">
                <div class="logo-container">
                    <div class="logo-ring ring-1"></div>
                    <div class="logo-ring ring-2"></div>
                    <div class="logo-ring ring-3"></div>
                    <div class="logo-hexagon">
                        <FileArchive size={28} class="logo-icon" />
                    </div>
                    <div class="logo-pulse"></div>
                </div>
                <div class="title-text">
                    <div class="title-main">
                        <h1>
                            <span class="title-char" style="--delay: 0">T</span>
                            <span class="title-char" style="--delay: 1">E</span>
                            <span class="title-char" style="--delay: 2">C</span>
                            <span class="title-char" style="--delay: 3">H</span>
                            <span class="title-space"></span>
                            <span class="title-char accent" style="--delay: 4">A</span>
                            <span class="title-char accent" style="--delay: 5">N</span>
                            <span class="title-char accent" style="--delay: 6">A</span>
                            <span class="title-char accent" style="--delay: 7">L</span>
                            <span class="title-char accent" style="--delay: 8">Y</span>
                            <span class="title-char accent" style="--delay: 9">Z</span>
                            <span class="title-char accent" style="--delay: 10">E</span>
                            <span class="title-char accent" style="--delay: 11">R</span>
                        </h1>
                        <div class="title-underline"></div>
                    </div>
                    <p class="subtitle">
                        <span class="subtitle-bracket">[</span>
                        <span class="subtitle-text">Palo Alto Tech Support Analysis Engine</span>
                        <span class="subtitle-bracket">]</span>
                        <span class="subtitle-version">v2.0</span>
                    </p>
                </div>
            </div>
            <div class="header-actions">
                <div class="status-indicator">
                    <div class="status-dot"></div>
                    <span>SYSTEM ONLINE</span>
                </div>
                <button class="btn-icon" on:click={loadSessions} title="Refresh">
                    <RefreshCw size={18} />
                    <div class="btn-glow"></div>
                </button>
            </div>
        </div>
        <div class="header-border"></div>
    </header>

    <!-- Navigation -->
    <nav class="nav-bar">
        <div class="nav-glow"></div>
        <div class="nav-content">
            <button
                class="nav-tab"
                class:active={activeTab === 'upload'}
                on:click={() => activeTab = 'upload'}
            >
                <div class="tab-bg"></div>
                <div class="tab-icon">
                    <Upload size={18} />
                </div>
                <span class="tab-label">Upload</span>
                <div class="tab-indicator"></div>
                <div class="tab-corner tl"></div>
                <div class="tab-corner tr"></div>
                <div class="tab-corner bl"></div>
                <div class="tab-corner br"></div>
            </button>
            <button
                class="nav-tab"
                class:active={activeTab === 'sessions'}
                on:click={() => activeTab = 'sessions'}
            >
                <div class="tab-bg"></div>
                <div class="tab-icon">
                    <Clock size={18} />
                </div>
                <span class="tab-label">Sessions</span>
                {#if sessions.length > 0}
                    <span class="badge-count" in:scale={{ duration: 300, easing: elasticOut }}>
                        <span class="badge-value">{sessions.length}</span>
                        <span class="badge-glow"></span>
                    </span>
                {/if}
                <div class="tab-indicator"></div>
                <div class="tab-corner tl"></div>
                <div class="tab-corner tr"></div>
                <div class="tab-corner bl"></div>
                <div class="tab-corner br"></div>
            </button>
            {#if selectedSession}
                <button
                    class="nav-tab"
                    class:active={activeTab === 'analysis'}
                    on:click={() => activeTab = 'analysis'}
                    in:fly={{ x: 20, duration: 300 }}
                >
                    <div class="tab-bg"></div>
                    <div class="tab-icon">
                        <Activity size={18} />
                    </div>
                    <span class="tab-label">Analysis</span>
                    {#if criticalCount > 0}
                        <span class="badge-count critical" in:scale={{ duration: 300, easing: elasticOut }}>
                            <span class="badge-value">{criticalCount}</span>
                            <span class="badge-pulse"></span>
                        </span>
                    {/if}
                    <div class="tab-indicator"></div>
                    <div class="tab-corner tl"></div>
                    <div class="tab-corner tr"></div>
                    <div class="tab-corner bl"></div>
                    <div class="tab-corner br"></div>
                </button>
            {/if}
            <button
                class="nav-tab"
                class:active={activeTab === 'compare'}
                on:click={() => activeTab = 'compare'}
            >
                <div class="tab-bg"></div>
                <div class="tab-icon">
                    <GitCompare size={18} />
                </div>
                <span class="tab-label">Compare</span>
                <div class="tab-indicator"></div>
                <div class="tab-corner tl"></div>
                <div class="tab-corner tr"></div>
                <div class="tab-corner bl"></div>
                <div class="tab-corner br"></div>
            </button>
        </div>
        <div class="nav-border"></div>
    </nav>

    <!-- Error Banner -->
    {#if error}
        <div class="error-banner" transition:slide={{ duration: 300 }}>
            <div class="error-glow"></div>
            <div class="error-icon">
                <AlertCircle size={18} />
            </div>
            <span class="error-text">{error}</span>
            <button class="btn-close" on:click={() => error = null}>
                <X size={16} />
            </button>
            <div class="error-scanline"></div>
        </div>
    {/if}

    <!-- Main Content -->
    <main class="main-content">
        <!-- Upload Tab -->
        {#if activeTab === 'upload'}
            <div class="tab-content" in:fade={{ duration: 300 }}>
                <div class="upload-container">
                    <div
                        class="drop-zone"
                        class:drag-over={dragOver}
                        class:uploading={uploading || analyzing}
                        on:dragover|preventDefault={() => dragOver = true}
                        on:dragleave={() => dragOver = false}
                        on:drop={handleDrop}
                        role="button"
                        tabindex="0"
                    >
                        <div class="drop-zone-bg"></div>
                        <div class="drop-zone-grid"></div>
                        <div class="drop-zone-border"></div>
                        <div class="drop-zone-corners">
                            <div class="corner tl"></div>
                            <div class="corner tr"></div>
                            <div class="corner bl"></div>
                            <div class="corner br"></div>
                        </div>
                        
                        {#if uploading || analyzing}
                            <div class="upload-progress-container" in:scale={{ duration: 400, easing: backOut }}>
                                <div class="progress-ring-wrapper">
                                    <div class="progress-ring-outer">
                                        <svg viewBox="0 0 120 120">
                                            <defs>
                                                <linearGradient id="progressGradient" x1="0%" y1="0%" x2="100%" y2="100%">
                                                    <stop offset="0%" stop-color="var(--neon-cyan)" />
                                                    <stop offset="50%" stop-color="var(--neon-purple)" />
                                                    <stop offset="100%" stop-color="var(--neon-pink)" />
                                                </linearGradient>
                                                <filter id="glow">
                                                    <feGaussianBlur stdDeviation="3" result="coloredBlur"/>
                                                    <feMerge>
                                                        <feMergeNode in="coloredBlur"/>
                                                        <feMergeNode in="SourceGraphic"/>
                                                    </feMerge>
                                                </filter>
                                            </defs>
                                            <circle class="progress-track" cx="60" cy="60" r="54" />
                                            <circle 
                                                class="progress-bar"
                                                cx="60" cy="60" r="54"
                                                style="stroke-dashoffset: {339 - (339 * uploadProgress / 100)}"
                                                filter="url(#glow)"
                                            />
                                        </svg>
                                    </div>
                                    <div class="progress-ring-inner">
                                        <div class="progress-value">
                                            <span class="value-number">{uploadProgress}</span>
                                            <span class="value-percent">%</span>
                                        </div>
                                    </div>
                                    <div class="progress-ring-particles">
                                        {#each Array(8) as _, i}
                                            <div class="ring-particle" style="--i: {i}"></div>
                                        {/each}
                                    </div>
                                </div>
                                
                                <div class="progress-info">
                                    {#if uploadPhase === 'uploading'}
                                        <h3 class="phase-title">
                                            <span class="phase-icon"><Upload size={20} /></span>
                                            UPLOADING
                                        </h3>
                                        <p class="phase-detail">{formatFileSize(uploadedBytes)} / {formatFileSize(totalBytes)}</p>
                                    {:else if uploadPhase === 'processing'}
                                        <h3 class="phase-title">
                                            <span class="phase-icon"><FileArchive size={20} /></span>
                                            PROCESSING
                                        </h3>
                                        <p class="phase-detail">Server receiving file...</p>
                                    {:else if uploadPhase === 'analyzing'}
                                        <h3 class="phase-title">
                                            <span class="phase-icon"><Zap size={20} /></span>
                                            ANALYZING
                                        </h3>
                                        <p class="phase-detail">Deep analysis in progress</p>
                                    {:else}
                                        <h3 class="phase-title">
                                            <span class="phase-icon loading"><Sparkles size={20} /></span>
                                            INITIALIZING
                                        </h3>
                                        <p class="phase-detail">Please wait...</p>
                                    {/if}
                                </div>
                                
                                <div class="progress-stages">
                                    <div class="stage" class:active={uploadPhase === 'uploading'} class:complete={['processing', 'analyzing'].includes(uploadPhase) || uploadProgress > 20}>
                                        <div class="stage-icon">
                                            <Upload size={16} />
                                        </div>
                                        <span class="stage-label">Upload</span>
                                        <div class="stage-glow"></div>
                                    </div>
                                    <div class="stage-connector" class:active={['processing', 'analyzing'].includes(uploadPhase) || uploadProgress > 20}>
                                        <div class="connector-line"></div>
                                        <div class="connector-pulse"></div>
                                    </div>
                                    <div class="stage" class:active={uploadPhase === 'processing'} class:complete={uploadPhase === 'analyzing' || uploadProgress > 50}>
                                        <div class="stage-icon">
                                            <FileArchive size={16} />
                                        </div>
                                        <span class="stage-label">Extract</span>
                                        <div class="stage-glow"></div>
                                    </div>
                                    <div class="stage-connector" class:active={uploadPhase === 'analyzing' || uploadProgress > 50}>
                                        <div class="connector-line"></div>
                                        <div class="connector-pulse"></div>
                                    </div>
                                    <div class="stage" class:active={uploadPhase === 'analyzing'} class:complete={uploadProgress === 100}>
                                        <div class="stage-icon">
                                            <Zap size={16} />
                                        </div>
                                        <span class="stage-label">Analyze</span>
                                        <div class="stage-glow"></div>
                                    </div>
                                </div>
                            </div>
                        {:else}
                            <div class="drop-content">
                                <div class="drop-icon-container">
                                    <div class="drop-icon-hexagon">
                                        <Upload size={36} class="drop-icon" />
                                    </div>
                                    <div class="drop-icon-ring ring-1"></div>
                                    <div class="drop-icon-ring ring-2"></div>
                                    <div class="drop-icon-ring ring-3"></div>
                                    <div class="drop-icon-particles">
                                        {#each Array(6) as _, i}
                                            <div class="icon-particle" style="--i: {i}"></div>
                                        {/each}
                                    </div>
                                </div>
                                <h2 class="drop-title">
                                    <span class="drop-title-bracket">&lt;</span>
                                    Drop Tech Support File
                                    <span class="drop-title-bracket">/&gt;</span>
                                </h2>
                                <p class="drop-subtitle">Upload a .tgz or .tar.gz file for comprehensive analysis</p>
                                <div class="file-types">
                                    <div class="file-type">
                                        <span class="file-ext">.tgz</span>
                                        <div class="file-type-glow"></div>
                                    </div>
                                    <div class="file-type">
                                        <span class="file-ext">.tar.gz</span>
                                        <div class="file-type-glow"></div>
                                    </div>
                                </div>
                            </div>
                            <input
                                type="file"
                                accept=".tgz,.tar.gz"
                                on:change={handleFileInput}
                                class="file-input"
                            />
                        {/if}
                    </div>

                    <div class="feature-cards">
                        {#each [
                            { icon: Shield, title: 'Security Analysis', desc: 'Deep inspection of security policies and configurations', color: 'cyan' },
                            { icon: Activity, title: 'Performance Metrics', desc: 'CPU, memory, and session utilization analysis', color: 'purple' },
                            { icon: Heart, title: 'Health Assessment', desc: 'System health and stability evaluation', color: 'pink' },
                            { icon: BarChart3, title: 'Scoring System', desc: 'Multi-dimensional scoring with actionable insights', color: 'green' }
                        ] as feature, i}
                            <div 
                                class="feature-card feature-{feature.color}"
                                in:fly={{ y: 30, delay: i * 100, duration: 400, easing: backOut }}
                            >
                                <div class="feature-card-bg"></div>
                                <div class="feature-card-border"></div>
                                <div class="feature-icon">
                                    <svelte:component this={feature.icon} size={28} />
                                    <div class="feature-icon-glow"></div>
                                </div>
                                <h4 class="feature-title">{feature.title}</h4>
                                <p class="feature-desc">{feature.desc}</p>
                                <div class="feature-corner tl"></div>
                                <div class="feature-corner br"></div>
                            </div>
                        {/each}
                    </div>
                </div>
            </div>
        {/if}

        <!-- Sessions Tab -->
        {#if activeTab === 'sessions'}
            <div class="tab-content" in:fade={{ duration: 300 }}>
                {#if loading}
                    <div class="loading-container">
                        <div class="loading-spinner">
                            <div class="spinner-ring ring-1"></div>
                            <div class="spinner-ring ring-2"></div>
                            <div class="spinner-ring ring-3"></div>
                            <div class="spinner-core">
                                <Zap size={28} class="spinner-icon" />
                            </div>
                        </div>
                        <p class="loading-text">Loading sessions<span class="loading-dots"></span></p>
                    </div>
                {:else if sessions.length === 0}
                    <div class="empty-state">
                        <div class="empty-icon">
                            <div class="empty-icon-hex">
                                <FileArchive size={56} />
                            </div>
                            <div class="empty-icon-ring"></div>
                        </div>
                        <h3 class="empty-title">No Analysis Sessions</h3>
                        <p class="empty-subtitle">Upload a tech support file to get started</p>
                        <button class="btn-primary" on:click={() => activeTab = 'upload'}>
                            <Upload size={18} />
                            <span>Upload File</span>
                            <div class="btn-glow"></div>
                        </button>
                    </div>
                {:else}
                    <div class="sessions-grid">
                        {#each sessions as session, i}
                            <div
                                class="session-card"
                                class:selected={selectedSession?.session_id === session.id}
                                on:click={() => loadSession(session.id)}
                                in:fly={{ y: 30, delay: i * 60, duration: 400, easing: backOut }}
                                role="button"
                                tabindex="0"
                            >
                                <div class="card-bg"></div>
                                <div class="card-border"></div>
                                <div class="card-glow"></div>
                                <div class="card-scanlines"></div>
                                
                                <div class="card-content">
                                    <div class="session-header">
                                        <div class="session-icon">
                                            <Server size={20} />
                                            <div class="session-icon-pulse"></div>
                                        </div>
                                        <div class="session-info">
                                            <h4 class="session-hostname">{session.firewall_hostname || 'Unknown Device'}</h4>
                                            <p class="session-filename">{session.filename}</p>
                                        </div>
                                    </div>

                                    <div class="session-meta">
                                        <span class="meta-item">
                                            <Clock size={12} />
                                            <span>{new Date(session.created_at).toLocaleDateString()}</span>
                                        </span>
                                        {#if session.score === undefined || session.score === null}
                                            <div class="session-status status-{session.status.toLowerCase()}">
                                                <span class="status-dot"></span>
                                                <span>{session.status}</span>
                                            </div>
                                        {/if}
                                    </div>

                                    {#if session.score !== undefined && session.score !== null}
                                        <div class="session-score" style="--score-color: {getScoreGradient(session.score)}">
                                            <svg class="score-ring" viewBox="0 0 80 80">
                                                <circle class="score-track" cx="40" cy="40" r="35" />
                                                <circle 
                                                    class="score-progress" 
                                                    cx="40" cy="40" r="35"
                                                    style="stroke-dashoffset: {220 - (220 * session.score / 100)}"
                                                />
                                            </svg>
                                            <div class="score-center">
                                                <span class="score-value">{session.score}</span>
                                                <span class="score-grade">{getGrade(session.score)}</span>
                                            </div>
                                        </div>
                                    {/if}

                                    <div class="session-actions">
                                        <button
                                            class="btn-delete"
                                            title="Delete Session"
                                            on:click={(e) => deleteSession(session.id, e)}
                                        >
                                            <Trash2 size={14} />
                                            <div class="btn-delete-glow"></div>
                                        </button>
                                    </div>
                                </div>
                                
                                <div class="card-corner tl"></div>
                                <div class="card-corner tr"></div>
                                <div class="card-corner bl"></div>
                                <div class="card-corner br"></div>
                            </div>
                        {/each}
                    </div>
                {/if}
            </div>
        {/if}

        <!-- Analysis Tab -->
        {#if activeTab === 'analysis' && selectedSession}
            <div class="tab-content analysis-view" in:fade={{ duration: 300 }}>
                <!-- Device Overview -->
                <section class="overview-section">
                    <div class="device-card">
                        <div class="device-card-bg"></div>
                        <div class="device-card-border"></div>
                        <div class="device-header">
                            <div class="device-icon">
                                <Server size={28} />
                                <div class="device-icon-ring"></div>
                            </div>
                            <div class="device-info">
                                <h2 class="device-hostname">{selectedSession.firewall_hostname || 'Unknown Device'}</h2>
                                {#if selectedSession.results?.firewall_info}
                                    <p class="device-model">
                                        <span class="model-badge">{selectedSession.results.firewall_info.model || 'Model N/A'}</span>
                                        <span class="serial-badge">{selectedSession.results.firewall_info.serial || 'Serial N/A'}</span>
                                    </p>
                                {/if}
                            </div>
                            <div class="device-status online">
                                <div class="status-indicator"></div>
                                <span>ANALYZED</span>
                            </div>
                        </div>

                        {#if selectedSession.results?.firewall_info}
                            <div class="device-details">
                                <div class="detail-item">
                                    <div class="detail-icon"><Layers size={16} /></div>
                                    <div class="detail-content">
                                        <span class="detail-label">Software</span>
                                        <span class="detail-value">{selectedSession.results.firewall_info.sw_version || 'N/A'}</span>
                                    </div>
                                </div>
                                <div class="detail-item">
                                    <div class="detail-icon"><Clock size={16} /></div>
                                    <div class="detail-content">
                                        <span class="detail-label">Uptime</span>
                                        <span class="detail-value">{selectedSession.results.firewall_info.uptime || 'N/A'}</span>
                                    </div>
                                </div>
                                <div class="detail-item">
                                    <div class="detail-icon"><Network size={16} /></div>
                                    <div class="detail-content">
                                        <span class="detail-label">HA State</span>
                                        <span class="detail-value">{selectedSession.results.firewall_info.ha_state || (selectedSession.results.firewall_info.ha_enabled ? 'Enabled' : 'Standalone')}</span>
                                    </div>
                                </div>
                                <div class="detail-item">
                                    <div class="detail-icon"><Settings size={16} /></div>
                                    <div class="detail-content">
                                        <span class="detail-label">Mode</span>
                                        <span class="detail-value">{selectedSession.results.firewall_info.system_mode || 'Normal'}</span>
                                    </div>
                                </div>
                            </div>
                        {/if}
                    </div>

                    <!-- Score Dashboard -->
                    {#if selectedSession.results?.score}
                        {@const score = selectedSession.results.score}
                        <div class="score-dashboard" in:fly={{ y: 20, duration: 400, delay: 200 }}>
                            <div class="main-score" style="--score-color: {getScoreGradient(score.overall)}">
                                <div class="main-score-container">
                                    <svg class="score-ring-svg" viewBox="0 0 140 140">
                                        <defs>
                                            <linearGradient id="scoreGradient" x1="0%" y1="0%" x2="100%" y2="100%">
                                                <stop offset="0%" stop-color="var(--score-color)" />
                                                <stop offset="100%" stop-color="var(--neon-purple)" />
                                            </linearGradient>
                                        </defs>
                                        <circle class="score-track-main" cx="70" cy="70" r="62" />
                                        <circle 
                                            class="score-progress-main" 
                                            cx="70" cy="70" r="62"
                                            style="stroke-dashoffset: {389 - (389 * score.overall / 100)}"
                                        />
                                    </svg>
                                    <div class="score-center-main">
                                        <span class="score-number">{score.overall}</span>
                                        <span class="score-grade-label">{score.grade}</span>
                                    </div>
                                    <div class="score-particles">
                                        {#each Array(12) as _, i}
                                            <div class="score-particle" style="--i: {i}"></div>
                                        {/each}
                                    </div>
                                </div>
                                <p class="score-title">Overall Score</p>
                            </div>

                            <div class="dimension-scores">
                                {#each [
                                    { key: 'health_score', label: 'Health', icon: Heart, color: 'pink' },
                                    { key: 'security_score', label: 'Security', icon: Shield, color: 'cyan' },
                                    { key: 'compliance_score', label: 'Compliance', icon: CheckCircle, color: 'green' },
                                    { key: 'utilization_score', label: 'Utilization', icon: Cpu, color: 'purple' }
                                ] as dim, i}
                                    <div 
                                        class="dimension-card dim-{dim.color}"
                                        in:fly={{ x: 20, delay: 300 + i * 100, duration: 400 }}
                                    >
                                        <div class="dimension-card-bg"></div>
                                        <div class="dimension-icon">
                                            <svelte:component this={dim.icon} size={22} />
                                        </div>
                                        <div class="dimension-info">
                                            <span class="dimension-value">{score[dim.key]}</span>
                                            <span class="dimension-label">{dim.label}</span>
                                        </div>
                                        <div class="dimension-bar">
                                            <div class="bar-track"></div>
                                            <div class="bar-fill" style="width: {score[dim.key]}%"></div>
                                            <div class="bar-glow" style="width: {score[dim.key]}%"></div>
                                        </div>
                                    </div>
                                {/each}
                            </div>
                        </div>
                    {/if}
                </section>

                <!-- System Issues Section -->
                <section class="system-issues-section" in:fly={{ y: 20, duration: 400, delay: 300 }}>
                    {#if selectedSession.results?.cli_data?.system_issues}
                        {@const issues = selectedSession.results.cli_data.system_issues}
                        <div class="issues-panel" class:empty={issues.length === 0}>
                            <div class="issues-panel-bg"></div>
                            <div class="issues-panel-border"></div>
                            <div class="issues-header">
                                <div class="issues-title">
                                    <div class="issues-icon" class:alert={issues.length > 0}>
                                        {#if issues.length > 0}
                                            <AlertTriangle size={22} />
                                        {:else}
                                            <CheckCircle size={22} />
                                        {/if}
                                    </div>
                                    <h3>System Issues</h3>
                                    {#if issues.length > 0}
                                        <span class="issues-count-badge">{issues.length}</span>
                                    {/if}
                                </div>
                            </div>
                            <div class="issues-content">
                                {#if issues.length > 0}
                                    <div class="issues-grid">
                                        {#each issues as issue, i}
                                            <div 
                                                class="issue-card severity-{issue.severity}"
                                                in:fly={{ y: 15, delay: i * 50, duration: 300 }}
                                            >
                                                <div class="issue-card-border"></div>
                                                <div class="issue-header">
                                                    <div class="issue-severity-dot {issue.severity}"></div>
                                                    <span class="issue-title-text">{issue.title}</span>
                                                    {#if issue.count > 1}
                                                        <span class="issue-count-badge">×{issue.count}</span>
                                                    {/if}
                                                </div>
                                                <div class="issue-category-tag">{issue.category}</div>
                                                <p class="issue-description">{issue.description}</p>
                                            </div>
                                        {/each}
                                    </div>
                                {:else}
                                    <div class="issues-empty">
                                        <CheckCircle size={40} />
                                        <p>No system issues detected</p>
                                    </div>
                                {/if}
                            </div>
                        </div>
                    {:else}
                        <div class="issues-panel empty">
                            <div class="issues-panel-bg"></div>
                            <div class="issues-panel-border"></div>
                            <div class="issues-header">
                                <div class="issues-title">
                                    <div class="issues-icon">
                                        <CheckCircle size={22} />
                                    </div>
                                    <h3>System Issues</h3>
                                </div>
                            </div>
                            <div class="issues-content">
                                <div class="issues-empty">
                                    <CheckCircle size={40} />
                                    <p>No system issues detected</p>
                                </div>
                            </div>
                        </div>
                    {/if}
                </section>

                <!-- Traffic Logs Section -->
                {#if selectedSession.results?.cli_data?.traffic_logs && selectedSession.results.cli_data.traffic_logs.length > 0}
                <section class="traffic-logs-section" in:fly={{ y: 20, duration: 400, delay: 320 }}>
                    <div class="section-header-bar">
                        <div class="section-icon">
                            <Network size={20} />
                        </div>
                        <h3>Traffic Logs</h3>
                        <span class="section-badge">{selectedSession.results.cli_data.traffic_logs.length} entries</span>
                    </div>

                    <div class="logs-stats-grid">
                        <div class="log-stat-card">
                            <div class="stat-icon"><Activity size={20} /></div>
                            <div class="stat-info">
                                <span class="stat-value">{selectedSession.results.cli_data.traffic_logs.length}</span>
                                <span class="stat-label">Total Entries</span>
                            </div>
                        </div>
                        <div class="log-stat-card">
                            <div class="stat-icon allowed"><CheckCircle size={20} /></div>
                            <div class="stat-info">
                                <span class="stat-value">{selectedSession.results.cli_data.traffic_logs.filter(l => l.action === 'allow').length}</span>
                                <span class="stat-label">Allowed</span>
                            </div>
                        </div>
                        <div class="log-stat-card">
                            <div class="stat-icon denied"><XCircle size={20} /></div>
                            <div class="stat-info">
                                <span class="stat-value">{selectedSession.results.cli_data.traffic_logs.filter(l => l.action === 'deny').length}</span>
                                <span class="stat-label">Denied</span>
                            </div>
                        </div>
                    </div>

                    <div class="logs-table-container">
                        <table class="logs-table">
                            <thead>
                                <tr>
                                    <th>Timestamp</th>
                                    <th>Source</th>
                                    <th>Destination</th>
                                    <th>Application</th>
                                    <th>Action</th>
                                    <th>Rule</th>
                                </tr>
                            </thead>
                            <tbody>
                                {#each selectedSession.results.cli_data.traffic_logs.slice(0, 50) as log}
                                    <tr class="log-row" class:denied={log.action === 'deny'}>
                                        <td class="timestamp">{log.timestamp || 'N/A'}</td>
                                        <td class="source">{log.source_ip || 'N/A'}:{log.source_port || ''}</td>
                                        <td class="dest">{log.dest_ip || 'N/A'}:{log.dest_port || ''}</td>
                                        <td class="app">{log.application || 'unknown'}</td>
                                        <td class="action" class:allow={log.action === 'allow'} class:deny={log.action === 'deny'}>
                                            {log.action || 'N/A'}
                                        </td>
                                        <td class="rule">{log.rule || 'N/A'}</td>
                                    </tr>
                                {/each}
                            </tbody>
                        </table>
                    </div>
                </section>
                {/if}

                <!-- Resource Metrics Section -->
                {#if selectedSession.results?.resource_metrics}
                    {@const metrics = selectedSession.results.resource_metrics}
                    <section class="resource-metrics-section" in:fly={{ y: 20, duration: 400, delay: 350 }}>
                        <div class="section-header-bar">
                            <div class="section-icon">
                                <HardDrive size={20} />
                            </div>
                            <h3>Hardware Resources</h3>
                        </div>
                        <div class="metrics-grid">
                            <div class="metric-card">
                                <div class="metric-card-bg"></div>
                                <div class="metric-header">
                                    <Cpu size={18} />
                                    <span>CPU (Mgmt Plane)</span>
                                </div>
                                <div class="metric-value-large">{metrics.cpu_mp_percent.toFixed(1)}%</div>
                                <div class="metric-bar-container">
                                    <div class="metric-bar-track"></div>
                                    <div 
                                        class="metric-bar-fill" 
                                        class:warning={metrics.cpu_mp_percent > 70} 
                                        class:critical={metrics.cpu_mp_percent > 90} 
                                        style="width: {Math.min(metrics.cpu_mp_percent, 100)}%"
                                    ></div>
                                </div>
                            </div>
                            {#if metrics.cpu_dp_percent && metrics.cpu_dp_percent.length > 0}
                                {@const avgDpCpu = metrics.cpu_dp_percent.reduce((a, b) => a + b, 0) / metrics.cpu_dp_percent.length}
                                <div class="metric-card">
                                    <div class="metric-card-bg"></div>
                                    <div class="metric-header">
                                        <Cpu size={18} />
                                        <span>CPU (Data Plane)</span>
                                    </div>
                                    <div class="metric-value-large">{avgDpCpu.toFixed(1)}%</div>
                                    <div class="metric-bar-container">
                                        <div class="metric-bar-track"></div>
                                        <div 
                                            class="metric-bar-fill" 
                                            class:warning={avgDpCpu > 70} 
                                            class:critical={avgDpCpu > 90} 
                                            style="width: {Math.min(avgDpCpu, 100)}%"
                                        ></div>
                                    </div>
                                </div>
                            {/if}
                            <div class="metric-card">
                                <div class="metric-card-bg"></div>
                                <div class="metric-header">
                                    <Database size={18} />
                                    <span>Memory</span>
                                </div>
                                <div class="metric-value-large">{metrics.memory_used_percent.toFixed(1)}%</div>
                                <div class="metric-subtext">{(metrics.memory_used_mb / 1024).toFixed(1)} / {(metrics.memory_total_mb / 1024).toFixed(1)} GB</div>
                                <div class="metric-bar-container">
                                    <div class="metric-bar-track"></div>
                                    <div 
                                        class="metric-bar-fill" 
                                        class:warning={metrics.memory_used_percent > 75} 
                                        class:critical={metrics.memory_used_percent > 90} 
                                        style="width: {Math.min(metrics.memory_used_percent, 100)}%"
                                    ></div>
                                </div>
                            </div>
                            <div class="metric-card">
                                <div class="metric-card-bg"></div>
                                <div class="metric-header">
                                    <Wifi size={18} />
                                    <span>Sessions</span>
                                </div>
                                <div class="metric-value-large">{metrics.sessions_utilization.toFixed(1)}%</div>
                                <div class="metric-subtext">{metrics.sessions_active.toLocaleString()} / {metrics.sessions_max.toLocaleString()}</div>
                                <div class="metric-bar-container">
                                    <div class="metric-bar-track"></div>
                                    <div 
                                        class="metric-bar-fill" 
                                        class:warning={metrics.sessions_utilization > 70} 
                                        class:critical={metrics.sessions_utilization > 85} 
                                        style="width: {Math.min(metrics.sessions_utilization, 100)}%"
                                    ></div>
                                </div>
                            </div>
                            <div class="metric-card">
                                <div class="metric-card-bg"></div>
                                <div class="metric-header">
                                    <Activity size={18} />
                                    <span>Packet Buffers</span>
                                </div>
                                <div class="metric-value-large">{metrics.packet_buffers_utilization.toFixed(1)}%</div>
                                <div class="metric-subtext">{metrics.packet_buffers_used.toLocaleString()} / {metrics.packet_buffers_max.toLocaleString()}</div>
                                <div class="metric-bar-container">
                                    <div class="metric-bar-track"></div>
                                    <div 
                                        class="metric-bar-fill" 
                                        class:warning={metrics.packet_buffers_utilization > 70} 
                                        class:critical={metrics.packet_buffers_utilization > 85} 
                                        style="width: {Math.min(metrics.packet_buffers_utilization, 100)}%"
                                    ></div>
                                </div>
                            </div>
                        </div>
                    </section>
                {/if}

                <!-- CLI Command Analysis Section -->
                {#if selectedSession.results?.cli_data}
                    {@const cli = selectedSession.results.cli_data}
                    {@const sessionUtil = cli.session_stats.max_sessions > 0 ? (cli.session_stats.active_sessions / cli.session_stats.max_sessions) * 100 : 0}
                    <section class="cli-analysis-section" in:fly={{ y: 20, duration: 400, delay: 400 }}>
                        <div class="cli-section-header">
                            <div class="cli-header-left">
                                <div class="cli-header-icon">
                                    <Terminal size={22} />
                                </div>
                                <h3>CLI Command Analysis</h3>
                            </div>
                            <div class="cli-header-badge">
                                <Zap size={14} />
                                <span>Real-time Data</span>
                            </div>
                        </div>

                        <!-- Session Stats & HA Status Row -->
                        <div class="cli-row-main">
                            <!-- Session Statistics Card -->
                            <div class="cli-card cli-card-sessions">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon sessions">
                                        <BarChart2 size={20} />
                                    </div>
                                    <h4>Session Statistics</h4>
                                </div>
                                <div class="cli-card-body">
                                    <div class="session-hero">
                                        <div class="hero-value">{cli.session_stats.active_sessions.toLocaleString()}</div>
                                        <div class="hero-label">Active Sessions</div>
                                        <div class="hero-progress">
                                            <div class="hero-progress-track"></div>
                                            <div class="hero-progress-fill" style="width: {Math.min(sessionUtil, 100)}%"></div>
                                        </div>
                                        <div class="hero-subtext">{sessionUtil.toFixed(1)}% of {cli.session_stats.max_sessions.toLocaleString()} max</div>
                                    </div>
                                    <div class="session-stats-grid">
                                        <div class="stat-item tcp">
                                            <div class="stat-dot"></div>
                                            <span class="stat-value">{cli.session_stats.tcp_sessions.toLocaleString()}</span>
                                            <span class="stat-label">TCP</span>
                                        </div>
                                        <div class="stat-item udp">
                                            <div class="stat-dot"></div>
                                            <span class="stat-value">{cli.session_stats.udp_sessions.toLocaleString()}</span>
                                            <span class="stat-label">UDP</span>
                                        </div>
                                        <div class="stat-item cps">
                                            <div class="stat-dot"></div>
                                            <span class="stat-value">{cli.session_stats.connections_per_second}</span>
                                            <span class="stat-label">CPS</span>
                                        </div>
                                        <div class="stat-item throughput">
                                            <div class="stat-dot"></div>
                                            <span class="stat-value">{(cli.session_stats.throughput_kbps / 1000).toFixed(1)}</span>
                                            <span class="stat-label">Mbps</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- HA Status Card -->
                            <div class="cli-card cli-card-ha">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon ha">
                                        <Copy size={20} />
                                    </div>
                                    <h4>High Availability</h4>
                                    <div class="ha-status-badge" class:enabled={cli.ha_status.enabled}>
                                        {cli.ha_status.enabled ? 'ENABLED' : 'DISABLED'}
                                    </div>
                                </div>
                                <div class="cli-card-body">
                                    {#if cli.ha_status.enabled}
                                        <div class="ha-visual">
                                            <div class="ha-node local">
                                                <div class="ha-node-icon" class:active={cli.ha_status.local_state === 'active'}>
                                                    <Server size={24} />
                                                </div>
                                                <div class="ha-node-label">Local</div>
                                                <div class="ha-node-state" class:active={cli.ha_status.local_state === 'active'}>
                                                    {cli.ha_status.local_state || 'Unknown'}
                                                </div>
                                            </div>
                                            <div class="ha-links">
                                                <div class="ha-link" class:up={cli.ha_status.ha1_link_up}>
                                                    <span class="link-label">HA1</span>
                                                    <div class="link-line"></div>
                                                    <div class="link-pulse"></div>
                                                </div>
                                                <div class="ha-link" class:up={cli.ha_status.ha2_link_up}>
                                                    <span class="link-label">HA2</span>
                                                    <div class="link-line"></div>
                                                    <div class="link-pulse"></div>
                                                </div>
                                            </div>
                                            <div class="ha-node peer">
                                                <div class="ha-node-icon" class:active={cli.ha_status.peer_state === 'active'} class:connected={cli.ha_status.peer_connected}>
                                                    <Server size={24} />
                                                </div>
                                                <div class="ha-node-label">Peer</div>
                                                <div class="ha-node-state" class:active={cli.ha_status.peer_state === 'active'}>
                                                    {cli.ha_status.peer_state || 'Unknown'}
                                                </div>
                                            </div>
                                        </div>
                                        <div class="ha-status-row">
                                            <div class="ha-status-item">
                                                <span class="ha-dot" class:ok={cli.ha_status.config_synced}></span>
                                                <span>Config Synced</span>
                                            </div>
                                            <div class="ha-status-item">
                                                <span class="ha-dot" class:ok={cli.ha_status.state_sync_complete}></span>
                                                <span>State Sync</span>
                                            </div>
                                            <div class="ha-status-item">
                                                <span class="ha-dot" class:ok={cli.ha_status.peer_connected}></span>
                                                <span>Peer Connected</span>
                                            </div>
                                        </div>
                                    {:else}
                                        <div class="ha-disabled">
                                            <AlertTriangle size={36} />
                                            <p>High Availability is not configured</p>
                                        </div>
                                    {/if}
                                </div>
                            </div>
                        </div>

                        <!-- Policy, Traffic, Environmental Row -->
                        <div class="cli-row-secondary">
                            <!-- Security Policies -->
                            <div class="cli-card cli-card-policies">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon policies">
                                        <Shield size={18} />
                                    </div>
                                    <h4>Security Policies</h4>
                                </div>
                                <div class="cli-card-body">
                                    <div class="policy-hero">
                                        <div class="policy-total">{cli.policy_stats.total_rules}</div>
                                        <div class="policy-label">Total Rules</div>
                                    </div>
                                    <div class="policy-breakdown">
                                        <div class="policy-item allow">
                                            <CheckCircle size={14} />
                                            <span class="policy-count">{cli.policy_stats.allow_rules}</span>
                                            <span class="policy-type">Allow</span>
                                        </div>
                                        <div class="policy-item deny">
                                            <XCircle size={14} />
                                            <span class="policy-count">{cli.policy_stats.deny_rules}</span>
                                            <span class="policy-type">Deny</span>
                                        </div>
                                        <div class="policy-item disabled" class:warn={cli.policy_stats.disabled_rules > 0}>
                                            <MinusCircle size={14} />
                                            <span class="policy-count">{cli.policy_stats.disabled_rules}</span>
                                            <span class="policy-type">Disabled</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Traffic Statistics -->
                            <div class="cli-card cli-card-traffic">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon traffic">
                                        <Activity size={18} />
                                    </div>
                                    <h4>Traffic Statistics</h4>
                                </div>
                                <div class="cli-card-body">
                                    <div class="traffic-grid">
                                        <div class="traffic-stat">
                                            <div class="traffic-value">{cli.traffic_stats.sessions_created.toLocaleString()}</div>
                                            <div class="traffic-label">Created</div>
                                        </div>
                                        <div class="traffic-stat">
                                            <div class="traffic-value">{cli.traffic_stats.sessions_closed.toLocaleString()}</div>
                                            <div class="traffic-label">Closed</div>
                                        </div>
                                        <div class="traffic-stat" class:warn={cli.traffic_stats.packets_dropped > 0}>
                                            <div class="traffic-value">{cli.traffic_stats.packets_dropped.toLocaleString()}</div>
                                            <div class="traffic-label">Dropped</div>
                                        </div>
                                        <div class="traffic-stat threats" class:warn={cli.traffic_stats.threats_detected > 0}>
                                            <div class="traffic-value">{cli.traffic_stats.threats_detected.toLocaleString()}</div>
                                            <div class="traffic-label">Threats</div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <!-- Environmental -->
                            <div class="cli-card cli-card-environmental">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon environmental">
                                        <Thermometer size={18} />
                                    </div>
                                    <h4>Environmental</h4>
                                </div>
                                <div class="cli-card-body">
                                    <div class="temp-display">
                                        <div class="temp-gauge">
                                            <div class="temp-value" class:warn={cli.environmentals.max_temperature > 70}>
                                                {cli.environmentals.avg_temperature.toFixed(0)}°
                                            </div>
                                            <div class="temp-label">Avg Temp</div>
                                        </div>
                                        <div class="temp-max">
                                            <span class="temp-max-label">Max:</span>
                                            <span class="temp-max-value" class:warn={cli.environmentals.max_temperature > 70}>
                                                {cli.environmentals.max_temperature}°C
                                            </span>
                                        </div>
                                    </div>
                                    <div class="hw-status-grid">
                                        <div class="hw-item">
                                            <Fan size={16} />
                                            <span class="hw-count ok">{cli.environmentals.fans_ok}</span>
                                            {#if cli.environmentals.fans_failed > 0}
                                                <span class="hw-count error">{cli.environmentals.fans_failed}</span>
                                            {/if}
                                            <span class="hw-label">Fans</span>
                                        </div>
                                        <div class="hw-item">
                                            <Zap size={16} />
                                            <span class="hw-count ok">{cli.environmentals.power_supplies_ok}</span>
                                            {#if cli.environmentals.power_supplies_failed > 0}
                                                <span class="hw-count error">{cli.environmentals.power_supplies_failed}</span>
                                            {/if}
                                            <span class="hw-label">PSU</span>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <!-- Admins & Interfaces Row -->
                        <div class="cli-row-tertiary">
                            <!-- Admin Accounts -->
                            <div class="cli-card cli-card-admins">
                                <div class="cli-card-bg"></div>
                                <div class="cli-card-border"></div>
                                <div class="cli-card-header">
                                    <div class="cli-card-icon admins">
                                        <Users size={18} />
                                    </div>
                                    <h4>Admin Accounts</h4>
                                    <span class="admin-count-badge" class:warn={cli.admin_users.length > 10}>
                                        {cli.admin_users.length}
                                    </span>
                                </div>
                                <div class="cli-card-body">
                                    <div class="admin-tags">
                                        {#each cli.admin_users.slice(0, 15) as admin}
                                            <span class="admin-tag">{admin}</span>
                                        {/each}
                                        {#if cli.admin_users.length > 15}
                                            <span class="admin-tag more">+{cli.admin_users.length - 15}</span>
                                        {/if}
                                    </div>
                                </div>
                            </div>

                            <!-- Network Interfaces -->
                            {#if cli.interfaces && cli.interfaces.length > 0}
                                <div class="cli-card cli-card-interfaces">
                                    <div class="cli-card-bg"></div>
                                    <div class="cli-card-border"></div>
                                    <div class="cli-card-header">
                                        <div class="cli-card-icon interfaces">
                                            <Network size={18} />
                                        </div>
                                        <h4>Network Interfaces</h4>
                                        <span class="interface-count-badge">{cli.interfaces.length}</span>
                                    </div>
                                    <div class="cli-card-body">
                                        <div class="interfaces-grid">
                                            {#each cli.interfaces.slice(0, 12) as iface}
                                                <div class="interface-chip" class:up={iface.status === 'up'}>
                                                    <span class="iface-dot"></span>
                                                    <span class="iface-name">{iface.name}</span>
                                                    {#if iface.zone}
                                                        <span class="iface-zone">{iface.zone}</span>
                                                    {/if}
                                                </div>
                                            {/each}
                                            {#if cli.interfaces.length > 12}
                                                <div class="interface-chip more">+{cli.interfaces.length - 12}</div>
                                            {/if}
                                        </div>
                                    </div>
                                </div>
                            {/if}
                        </div>
                    </section>
                {/if}

                <!-- ACC (Application Command Center) Section -->
                {#if selectedSession.results?.cli_data?.acc_data && selectedSession.results.cli_data.acc_data.top_applications?.length > 0}
                <section class="acc-section" in:fly={{ y: 20, duration: 400, delay: 430 }}>
                    <div class="section-header-bar">
                        <div class="section-icon">
                            <Activity size={20} />
                        </div>
                        <h3>Application Command Center</h3>
                    </div>

                    <div class="acc-grid">
                        <!-- Top Applications -->
                        <div class="acc-card">
                            <h4 class="acc-card-title">
                                <Layers size={16} />
                                Top Applications
                            </h4>
                            <div class="acc-list">
                                {#each selectedSession.results.cli_data.acc_data.top_applications.slice(0, 10) as app}
                                    <div class="acc-item">
                                        <span class="acc-item-name">{app.name}</span>
                                        <span class="acc-item-value">{app.sessions || 0} sessions</span>
                                        <div class="acc-bar" style="width: {Math.min(100, (app.sessions / selectedSession.results.cli_data.acc_data.top_applications[0].sessions) * 100)}%"></div>
                                    </div>
                                {/each}
                            </div>
                        </div>

                        <!-- Top Users -->
                        {#if selectedSession.results.cli_data.acc_data.top_users?.length > 0}
                        <div class="acc-card">
                            <h4 class="acc-card-title">
                                <Users size={16} />
                                Top Users
                            </h4>
                            <div class="acc-list">
                                {#each selectedSession.results.cli_data.acc_data.top_users.slice(0, 10) as user}
                                    <div class="acc-item">
                                        <span class="acc-item-name">{user.name}</span>
                                        <span class="acc-item-value">{user.sessions || 0} sessions</span>
                                        <div class="acc-bar user-bar" style="width: {Math.min(100, (user.sessions / selectedSession.results.cli_data.acc_data.top_users[0].sessions) * 100)}%"></div>
                                    </div>
                                {/each}
                            </div>
                        </div>
                        {/if}

                        <!-- Top Destinations -->
                        {#if selectedSession.results.cli_data.acc_data.top_destinations?.length > 0}
                        <div class="acc-card">
                            <h4 class="acc-card-title">
                                <Network size={16} />
                                Top Destinations
                            </h4>
                            <div class="acc-list">
                                {#each selectedSession.results.cli_data.acc_data.top_destinations.slice(0, 10) as dest}
                                    <div class="acc-item">
                                        <span class="acc-item-name">{dest.name}</span>
                                        <span class="acc-item-value">{dest.bytes ? formatFileSize(dest.bytes) : dest.sessions + ' sessions'}</span>
                                        <div class="acc-bar dest-bar" style="width: {Math.min(100, ((dest.bytes || dest.sessions) / (selectedSession.results.cli_data.acc_data.top_destinations[0].bytes || selectedSession.results.cli_data.acc_data.top_destinations[0].sessions)) * 100)}%"></div>
                                    </div>
                                {/each}
                            </div>
                        </div>
                        {/if}
                    </div>
                </section>
                {/if}

                <!-- Findings Section -->
                {#if findings.length > 0 || selectedSession.findings_summary}
                    <section class="findings-section" in:fly={{ y: 20, duration: 400, delay: 450 }}>
                        <div class="findings-panel">
                            <div class="findings-panel-bg"></div>
                            <div class="findings-panel-border"></div>
                            
                            <div class="findings-header">
                                <div class="findings-title">
                                    <div class="findings-icon">
                                        <Eye size={22} />
                                    </div>
                                    <h3>Findings</h3>
                                </div>
                                
                                <!-- Severity Badges -->
                                {#if selectedSession.findings_summary}
                                    <div class="severity-badges">
                                        <button 
                                            class="sev-badge critical" 
                                            class:active={severityFilter === 'critical'}
                                            on:click={() => severityFilter = severityFilter === 'critical' ? 'all' : 'critical'}
                                        >
                                            <AlertOctagon size={12} />
                                            <span>{selectedSession.findings_summary.critical}</span>
                                        </button>
                                        <button 
                                            class="sev-badge high" 
                                            class:active={severityFilter === 'high'}
                                            on:click={() => severityFilter = severityFilter === 'high' ? 'all' : 'high'}
                                        >
                                            <Flame size={12} />
                                            <span>{selectedSession.findings_summary.high}</span>
                                        </button>
                                        <button 
                                            class="sev-badge medium" 
                                            class:active={severityFilter === 'medium'}
                                            on:click={() => severityFilter = severityFilter === 'medium' ? 'all' : 'medium'}
                                        >
                                            <AlertTriangle size={12} />
                                            <span>{selectedSession.findings_summary.medium}</span>
                                        </button>
                                        <button 
                                            class="sev-badge low" 
                                            class:active={severityFilter === 'low'}
                                            on:click={() => severityFilter = severityFilter === 'low' ? 'all' : 'low'}
                                        >
                                            <Info size={12} />
                                            <span>{selectedSession.findings_summary.low}</span>
                                        </button>
                                        <button 
                                            class="sev-badge info" 
                                            class:active={severityFilter === 'info'}
                                            on:click={() => severityFilter = severityFilter === 'info' ? 'all' : 'info'}
                                        >
                                            <Sparkles size={12} />
                                            <span>{selectedSession.findings_summary.info}</span>
                                        </button>
                                    </div>
                                {/if}
                                
                                <div class="findings-search">
                                    <input 
                                        type="text" 
                                        placeholder="Search findings..."
                                        bind:value={searchQuery}
                                        class="search-input"
                                    />
                                </div>
                            </div>

                            <!-- Findings Table -->
                            <div class="findings-table-container">
                                <table class="findings-table">
                                    <thead>
                                        <tr>
                                            <th class="col-severity">Severity</th>
                                            <th class="col-title">Finding</th>
                                            <th class="col-category">Category</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {#each paginatedFindings as finding (finding.id)}
                                            <tr 
                                                class="finding-row severity-{finding.severity}"
                                                class:selected={selectedFinding?.id === finding.id}
                                                on:click={() => selectedFinding = selectedFinding?.id === finding.id ? null : finding}
                                            >
                                                <td class="col-severity">
                                                    <span class="severity-dot-cell {finding.severity}"></span>
                                                </td>
                                                <td class="col-title">{finding.title}</td>
                                                <td class="col-category">{categoryDisplayName[finding.category] || finding.category}</td>
                                            </tr>
                                        {:else}
                                            <tr>
                                                <td colspan="3" class="no-findings-cell">
                                                    <CheckCircle size={24} />
                                                    <span>No findings match your criteria</span>
                                                </td>
                                            </tr>
                                        {/each}
                                    </tbody>
                                </table>
                            </div>

                            <!-- Finding Detail Panel -->
                            {#if selectedFinding}
                                <div class="finding-detail-panel" transition:slide={{ duration: 250 }}>
                                    <div class="detail-panel-bg"></div>
                                    <div class="detail-header">
                                        <div class="detail-title-row">
                                            <span class="severity-badge-large {selectedFinding.severity}">
                                                {selectedFinding.severity.toUpperCase()}
                                            </span>
                                            <h4>{selectedFinding.title}</h4>
                                        </div>
                                        <button class="close-detail-btn" on:click={() => selectedFinding = null}>
                                            <X size={18} />
                                        </button>
                                    </div>
                                    <div class="detail-body">
                                        <div class="detail-section">
                                            <span class="detail-label">Category</span>
                                            <p>{categoryDisplayName[selectedFinding.category] || selectedFinding.category}</p>
                                        </div>
                                        <div class="detail-section">
                                            <span class="detail-label">Description</span>
                                            <p>{selectedFinding.description}</p>
                                        </div>
                                        {#if selectedFinding.evidence}
                                            <div class="detail-section">
                                                <span class="detail-label">Evidence</span>
                                                <code class="detail-code">{selectedFinding.evidence}</code>
                                            </div>
                                        {/if}
                                        {#if selectedFinding.recommendation}
                                            <div class="detail-section recommendation">
                                                <span class="detail-label">Recommendation</span>
                                                <p>{selectedFinding.recommendation}</p>
                                            </div>
                                        {/if}
                                    </div>
                                </div>
                            {/if}

                            <!-- Pagination -->
                            {#if totalPages > 1}
                                <div class="pagination">
                                    <button class="page-btn" disabled={currentPage === 1} on:click={() => currentPage = 1}>
                                        First
                                    </button>
                                    <button class="page-btn" disabled={currentPage === 1} on:click={() => currentPage--}>
                                        Prev
                                    </button>
                                    <span class="page-info">
                                        Page {currentPage} of {totalPages}
                                        <span class="page-count">({filteredFindings.length} findings)</span>
                                    </span>
                                    <button class="page-btn" disabled={currentPage === totalPages} on:click={() => currentPage++}>
                                        Next
                                    </button>
                                    <button class="page-btn" disabled={currentPage === totalPages} on:click={() => currentPage = totalPages}>
                                        Last
                                    </button>
                                </div>
                            {/if}
                        </div>
                    </section>
                {/if}

                <!-- Export Actions -->
                <section class="export-section" in:fly={{ y: 20, duration: 400, delay: 500 }}>
                    <h3 class="export-title">
                        <Download size={20} />
                        Export Report
                    </h3>
                    <div class="export-buttons">
                        {#each ['html', 'csv', 'xlsx', 'pdf'] as format}
                            <button class="export-btn" on:click={() => downloadReport(format)}>
                                <FileText size={16} />
                                <span>{format.toUpperCase()}</span>
                                <div class="export-btn-glow"></div>
                            </button>
                        {/each}
                    </div>
                </section>

            </div>
        {/if}

        <!-- Compare Tab -->
        {#if activeTab === 'compare'}
            <div class="tab-content" in:fade={{ duration: 300 }}>
                <div class="compare-container">
                    <div class="compare-header">
                        <div class="compare-icon">
                            <GitCompare size={32} />
                            <div class="compare-icon-ring"></div>
                        </div>
                        <h2>Session Comparison</h2>
                        <p>Compare two analysis sessions to track changes</p>
                    </div>

                    <div class="compare-selectors">
                        <div class="selector-card">
                            <label class="selector-label">Baseline Session</label>
                            <select bind:value={compareBaseline} class="selector-select">
                                <option value="">Select baseline...</option>
                                {#each sessions as session}
                                    <option value={session.id}>
                                        {session.firewall_hostname || session.filename} - {new Date(session.created_at).toLocaleDateString()}
                                    </option>
                                {/each}
                            </select>
                        </div>
                        
                        <div class="compare-arrow">
                            <ChevronRight size={24} />
                        </div>
                        
                        <div class="selector-card">
                            <label class="selector-label">Target Session</label>
                            <select bind:value={compareTarget} class="selector-select">
                                <option value="">Select target...</option>
                                {#each sessions as session}
                                    <option value={session.id}>
                                        {session.firewall_hostname || session.filename} - {new Date(session.created_at).toLocaleDateString()}
                                    </option>
                                {/each}
                            </select>
                        </div>
                        
                        <button 
                            class="btn-compare"
                            on:click={runComparison}
                            disabled={!compareBaseline || !compareTarget || comparing}
                        >
                            {#if comparing}
                                <RefreshCw size={18} class="spin" />
                                <span>Comparing...</span>
                            {:else}
                                <GitCompare size={18} />
                                <span>Compare</span>
                            {/if}
                            <div class="btn-glow"></div>
                        </button>
                    </div>

                    {#if comparisonResult}
                        <div class="comparison-results" in:fly={{ y: 20, duration: 400 }}>
                            <div class="result-summary">
                                <div class="summary-stat new">
                                    <span class="stat-value">{comparisonResult.new_findings?.length || 0}</span>
                                    <span class="stat-label">New Issues</span>
                                </div>
                                <div class="summary-stat resolved">
                                    <span class="stat-value">{comparisonResult.resolved_findings?.length || 0}</span>
                                    <span class="stat-label">Resolved</span>
                                </div>
                                <div class="summary-stat delta" class:positive={comparisonResult.score_delta >= 0} class:negative={comparisonResult.score_delta < 0}>
                                    <span class="stat-value">{comparisonResult.score_delta >= 0 ? '+' : ''}{comparisonResult.score_delta}</span>
                                    <span class="stat-label">Score Change</span>
                                </div>
                            </div>
                        </div>
                    {:else}
                        <div class="compare-empty">
                            <GitCompare size={48} />
                            <p>Select two sessions to compare</p>
                        </div>
                    {/if}
                </div>
            </div>
        {/if}
    </main>
</div>

<style>
    /* ═══════════════════════════════════════════════════════════════════════════
       CSS Variables - Neon Cyberpunk Theme
       ═══════════════════════════════════════════════════════════════════════════ */
    :root {
        /* Core Neon Colors */
        --neon-cyan: #00f0ff;
        --neon-cyan-dim: rgba(0, 240, 255, 0.5);
        --neon-purple: #bf5af2;
        --neon-purple-dim: rgba(191, 90, 242, 0.5);
        --neon-pink: #ff2d92;
        --neon-pink-dim: rgba(255, 45, 146, 0.5);
        --neon-green: #00ff88;
        --neon-green-dim: rgba(0, 255, 136, 0.5);
        --neon-yellow: #ffcc00;
        --neon-orange: #ff9500;
        --neon-red: #ff0040;
        --neon-red-dim: rgba(255, 0, 64, 0.5);
        
        /* Backgrounds */
        --bg-dark: #0a0e17;
        --bg-darker: #050810;
        --bg-card: rgba(15, 23, 42, 0.7);
        --bg-card-hover: rgba(20, 30, 55, 0.8);
        --bg-glass: rgba(15, 23, 42, 0.4);
        
        /* Borders */
        --border-subtle: rgba(0, 240, 255, 0.1);
        --border-glow: rgba(0, 240, 255, 0.3);
        --border-active: rgba(0, 240, 255, 0.6);
        
        /* Text */
        --text-primary: #f0f6ff;
        --text-secondary: rgba(240, 246, 255, 0.7);
        --text-muted: rgba(240, 246, 255, 0.4);
        
        /* Gradients */
        --gradient-cyber: linear-gradient(135deg, var(--neon-cyan), var(--neon-purple), var(--neon-pink));
        --gradient-aurora: linear-gradient(135deg, rgba(0, 240, 255, 0.1), rgba(191, 90, 242, 0.1), rgba(255, 45, 146, 0.1));
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Base Container
       ═══════════════════════════════════════════════════════════════════════════ */
    .tech-analyzer {
        position: relative;
        min-height: 100vh;
        background: var(--bg-dark);
        color: var(--text-primary);
        font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
        overflow-x: hidden;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Advanced Animated Background Layer
       ═══════════════════════════════════════════════════════════════════════════ */
    .bg-layer {
        position: fixed;
        inset: 0;
        z-index: 0;
        overflow: hidden;
        pointer-events: none;
    }

    .bg-grid {
        position: absolute;
        inset: 0;
        background-image: 
            linear-gradient(rgba(0, 240, 255, 0.03) 1px, transparent 1px),
            linear-gradient(90deg, rgba(0, 240, 255, 0.03) 1px, transparent 1px);
        background-size: 50px 50px;
        animation: gridMove 20s linear infinite;
    }

    @keyframes gridMove {
        0% { transform: translate(0, 0); }
        100% { transform: translate(50px, 50px); }
    }

    .bg-scanlines {
        position: absolute;
        inset: 0;
        background: repeating-linear-gradient(
            0deg,
            transparent,
            transparent 2px,
            rgba(0, 0, 0, 0.1) 2px,
            rgba(0, 0, 0, 0.1) 4px
        );
        animation: scanlines 0.1s linear infinite;
        opacity: 0.3;
    }

    @keyframes scanlines {
        0% { transform: translateY(0); }
        100% { transform: translateY(4px); }
    }

    .bg-noise {
        position: absolute;
        inset: 0;
        background: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)' opacity='0.02'/%3E%3C/svg%3E");
        opacity: 0.5;
    }

    /* Floating Particles */
    .particle {
        position: absolute;
        background: var(--neon-cyan);
        border-radius: 50%;
        animation: particleFloat linear infinite;
        box-shadow: 0 0 10px var(--neon-cyan);
    }

    @keyframes particleFloat {
        0% { transform: translateY(100vh) rotate(0deg); opacity: 0; }
        10% { opacity: var(--opacity, 0.3); }
        90% { opacity: var(--opacity, 0.3); }
        100% { transform: translateY(-100vh) rotate(720deg); opacity: 0; }
    }

    /* Aurora Effects */
    .aurora {
        position: absolute;
        border-radius: 50%;
        filter: blur(100px);
        animation: auroraFloat 15s ease-in-out infinite;
    }

    .aurora-1 {
        width: 600px;
        height: 600px;
        background: radial-gradient(circle, rgba(0, 240, 255, 0.15) 0%, transparent 70%);
        top: -200px;
        right: -100px;
        animation-delay: 0s;
    }

    .aurora-2 {
        width: 800px;
        height: 800px;
        background: radial-gradient(circle, rgba(191, 90, 242, 0.12) 0%, transparent 70%);
        bottom: -300px;
        left: -200px;
        animation-delay: -5s;
    }

    .aurora-3 {
        width: 500px;
        height: 500px;
        background: radial-gradient(circle, rgba(255, 45, 146, 0.1) 0%, transparent 70%);
        top: 50%;
        left: 50%;
        transform: translate(-50%, -50%);
        animation-delay: -10s;
    }

    @keyframes auroraFloat {
        0%, 100% { transform: translate(0, 0) scale(1); }
        25% { transform: translate(30px, -30px) scale(1.1); }
        50% { transform: translate(-20px, 20px) scale(0.95); }
        75% { transform: translate(-30px, -20px) scale(1.05); }
    }

    /* Holographic Rings */
    .holo-ring {
        position: absolute;
        border: 1px solid;
        border-radius: 50%;
        animation: holoRotate linear infinite;
    }

    .holo-ring-1 {
        width: 300px;
        height: 300px;
        border-color: rgba(0, 240, 255, 0.1);
        top: 20%;
        right: 10%;
        animation-duration: 30s;
    }

    .holo-ring-2 {
        width: 400px;
        height: 400px;
        border-color: rgba(191, 90, 242, 0.08);
        bottom: 10%;
        left: 5%;
        animation-duration: 45s;
        animation-direction: reverse;
    }

    .holo-ring-3 {
        width: 250px;
        height: 250px;
        border-color: rgba(255, 45, 146, 0.06);
        top: 60%;
        right: 30%;
        animation-duration: 25s;
    }

    @keyframes holoRotate {
        0% { transform: rotate(0deg); }
        100% { transform: rotate(360deg); }
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Header Styles
       ═══════════════════════════════════════════════════════════════════════════ */
    .page-header {
        position: relative;
        z-index: 100;
        background: rgba(10, 14, 23, 0.9);
        backdrop-filter: blur(20px);
        border-bottom: 1px solid var(--border-subtle);
    }

    .header-glow {
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        height: 100%;
        background: linear-gradient(180deg, rgba(0, 240, 255, 0.05) 0%, transparent 100%);
        pointer-events: none;
    }

    .header-content {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 1rem 2rem;
        max-width: 1800px;
        margin: 0 auto;
    }

    .title-section {
        display: flex;
        align-items: center;
        gap: 1.25rem;
    }

    .logo-container {
        position: relative;
        width: 60px;
        height: 60px;
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .logo-ring {
        position: absolute;
        border: 1px solid;
        border-radius: 50%;
        animation: logoRingSpin linear infinite;
    }

    .logo-ring.ring-1 {
        inset: 0;
        border-color: var(--neon-cyan);
        opacity: 0.5;
        animation-duration: 8s;
    }

    .logo-ring.ring-2 {
        inset: 4px;
        border-color: var(--neon-purple);
        opacity: 0.3;
        animation-duration: 12s;
        animation-direction: reverse;
    }

    .logo-ring.ring-3 {
        inset: 8px;
        border-color: var(--neon-pink);
        opacity: 0.2;
        animation-duration: 6s;
    }

    @keyframes logoRingSpin {
        0% { transform: rotate(0deg); }
        100% { transform: rotate(360deg); }
    }

    .logo-hexagon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 44px;
        height: 44px;
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.2), rgba(191, 90, 242, 0.2));
        clip-path: polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%);
    }

    :global(.logo-icon) {
        color: var(--neon-cyan);
        filter: drop-shadow(0 0 10px var(--neon-cyan));
    }

    .logo-pulse {
        position: absolute;
        inset: -5px;
        border: 2px solid var(--neon-cyan);
        border-radius: 50%;
        animation: logoPulse 2s ease-out infinite;
        opacity: 0;
    }

    @keyframes logoPulse {
        0% { transform: scale(0.8); opacity: 0.6; }
        100% { transform: scale(1.4); opacity: 0; }
    }

    .title-text {
        display: flex;
        flex-direction: column;
        gap: 0.25rem;
    }

    .title-main h1 {
        display: flex;
        align-items: center;
        margin: 0;
        font-size: 1.75rem;
        font-weight: 700;
        letter-spacing: 0.1em;
    }

    .title-char {
        display: inline-block;
        animation: titleCharGlow 3s ease-in-out infinite;
        animation-delay: calc(var(--delay) * 0.1s);
    }

    .title-char.accent {
        color: var(--neon-cyan);
        text-shadow: 0 0 20px var(--neon-cyan-dim);
    }

    .title-space {
        width: 0.5em;
    }

    @keyframes titleCharGlow {
        0%, 100% { opacity: 1; }
        50% { opacity: 0.7; text-shadow: 0 0 30px var(--neon-cyan); }
    }

    .title-underline {
        height: 2px;
        background: linear-gradient(90deg, var(--neon-cyan), var(--neon-purple), transparent);
        margin-top: 0.25rem;
        animation: underlineGlow 2s ease-in-out infinite alternate;
    }

    @keyframes underlineGlow {
        0% { opacity: 0.5; box-shadow: 0 0 10px var(--neon-cyan); }
        100% { opacity: 1; box-shadow: 0 0 20px var(--neon-cyan); }
    }

    .subtitle {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.75rem;
        color: var(--text-secondary);
        letter-spacing: 0.05em;
        text-transform: uppercase;
    }

    .subtitle-bracket {
        color: var(--neon-purple);
        font-weight: 700;
    }

    .subtitle-version {
        padding: 0.125rem 0.5rem;
        background: rgba(191, 90, 242, 0.15);
        border: 1px solid rgba(191, 90, 242, 0.3);
        border-radius: 4px;
        font-size: 0.625rem;
        color: var(--neon-purple);
    }

    .header-actions {
        display: flex;
        align-items: center;
        gap: 1rem;
    }

    .status-indicator {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.5rem 1rem;
        background: rgba(0, 255, 136, 0.1);
        border: 1px solid rgba(0, 255, 136, 0.3);
        border-radius: 20px;
        font-size: 0.625rem;
        font-weight: 600;
        letter-spacing: 0.1em;
        color: var(--neon-green);
    }

    .status-dot {
        width: 8px;
        height: 8px;
        background: var(--neon-green);
        border-radius: 50%;
        box-shadow: 0 0 10px var(--neon-green);
        animation: statusPulse 2s ease-in-out infinite;
    }

    @keyframes statusPulse {
        0%, 100% { opacity: 1; transform: scale(1); }
        50% { opacity: 0.6; transform: scale(0.8); }
    }

    .btn-icon {
        position: relative;
        width: 44px;
        height: 44px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        color: var(--text-secondary);
        cursor: pointer;
        transition: all 0.3s ease;
        overflow: hidden;
    }

    .btn-icon:hover {
        background: var(--bg-card-hover);
        border-color: var(--border-glow);
        color: var(--neon-cyan);
        transform: translateY(-2px);
    }

    .btn-icon .btn-glow {
        position: absolute;
        inset: 0;
        background: radial-gradient(circle at center, rgba(0, 240, 255, 0.2), transparent);
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .btn-icon:hover .btn-glow {
        opacity: 1;
    }

    .header-border {
        height: 1px;
        background: linear-gradient(90deg, transparent, var(--neon-cyan), var(--neon-purple), var(--neon-pink), transparent);
        opacity: 0.3;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Navigation
       ═══════════════════════════════════════════════════════════════════════════ */
    .nav-bar {
        position: relative;
        z-index: 90;
        background: rgba(10, 14, 23, 0.8);
        backdrop-filter: blur(10px);
    }

    .nav-glow {
        position: absolute;
        inset: 0;
        background: linear-gradient(180deg, rgba(0, 240, 255, 0.02) 0%, transparent 100%);
        pointer-events: none;
    }

    .nav-content {
        display: flex;
        gap: 0.5rem;
        padding: 0.75rem 2rem;
        max-width: 1800px;
        margin: 0 auto;
    }

    .nav-tab {
        position: relative;
        display: flex;
        align-items: center;
        gap: 0.625rem;
        padding: 0.75rem 1.25rem;
        background: transparent;
        border: 1px solid transparent;
        border-radius: 12px;
        color: var(--text-secondary);
        font-size: 0.875rem;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.3s ease;
        overflow: hidden;
    }

    .nav-tab .tab-bg {
        position: absolute;
        inset: 0;
        background: transparent;
        transition: background 0.3s ease;
    }

    .nav-tab:hover .tab-bg {
        background: rgba(0, 240, 255, 0.05);
    }

    .nav-tab.active .tab-bg {
        background: rgba(0, 240, 255, 0.1);
    }

    .nav-tab:hover {
        border-color: var(--border-subtle);
        color: var(--text-primary);
    }

    .nav-tab.active {
        border-color: var(--border-glow);
        color: var(--neon-cyan);
    }

    .tab-icon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .tab-label {
        position: relative;
        z-index: 1;
    }

    .tab-indicator {
        position: absolute;
        bottom: 0;
        left: 50%;
        width: 0;
        height: 2px;
        background: var(--gradient-cyber);
        transform: translateX(-50%);
        transition: width 0.3s ease;
        box-shadow: 0 0 15px var(--neon-cyan);
    }

    .nav-tab.active .tab-indicator {
        width: 70%;
    }

    .tab-corner {
        position: absolute;
        width: 6px;
        height: 6px;
        border: 1px solid transparent;
        transition: border-color 0.3s ease;
    }

    .tab-corner.tl { top: 4px; left: 4px; border-top-color: inherit; border-left-color: inherit; }
    .tab-corner.tr { top: 4px; right: 4px; border-top-color: inherit; border-right-color: inherit; }
    .tab-corner.bl { bottom: 4px; left: 4px; border-bottom-color: inherit; border-left-color: inherit; }
    .tab-corner.br { bottom: 4px; right: 4px; border-bottom-color: inherit; border-right-color: inherit; }

    .nav-tab.active .tab-corner {
        border-color: var(--neon-cyan);
    }

    .badge-count {
        position: relative;
        padding: 0.125rem 0.625rem;
        background: rgba(0, 240, 255, 0.15);
        border: 1px solid rgba(0, 240, 255, 0.3);
        border-radius: 12px;
        font-size: 0.75rem;
        font-weight: 600;
        color: var(--neon-cyan);
        z-index: 1;
    }

    .badge-count.critical {
        background: rgba(255, 0, 64, 0.15);
        border-color: rgba(255, 0, 64, 0.3);
        color: var(--neon-red);
    }

    .badge-count.critical .badge-pulse {
        position: absolute;
        inset: -2px;
        border: 1px solid var(--neon-red);
        border-radius: 14px;
        animation: badgePulse 1.5s ease-out infinite;
    }

    @keyframes badgePulse {
        0% { transform: scale(1); opacity: 0.8; }
        100% { transform: scale(1.5); opacity: 0; }
    }

    .nav-border {
        height: 1px;
        background: linear-gradient(90deg, transparent, var(--border-subtle), transparent);
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Error Banner
       ═══════════════════════════════════════════════════════════════════════════ */
    .error-banner {
        position: relative;
        display: flex;
        align-items: center;
        gap: 0.75rem;
        margin: 1rem 2rem;
        padding: 1rem 1.25rem;
        background: rgba(255, 0, 64, 0.1);
        border: 1px solid rgba(255, 0, 64, 0.3);
        border-radius: 12px;
        overflow: hidden;
    }

    .error-glow {
        position: absolute;
        inset: 0;
        background: radial-gradient(ellipse at left, rgba(255, 0, 64, 0.1), transparent 50%);
    }

    .error-icon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--neon-red);
        animation: errorPulse 1s ease-in-out infinite;
    }

    @keyframes errorPulse {
        0%, 100% { opacity: 1; }
        50% { opacity: 0.6; }
    }

    .error-text {
        position: relative;
        z-index: 1;
        flex: 1;
        color: var(--neon-red);
        font-size: 0.875rem;
    }

    .error-scanline {
        position: absolute;
        inset: 0;
        background: repeating-linear-gradient(
            0deg,
            transparent,
            transparent 2px,
            rgba(255, 0, 64, 0.03) 2px,
            rgba(255, 0, 64, 0.03) 4px
        );
        animation: scanlines 0.1s linear infinite;
    }

    .btn-close {
        position: relative;
        z-index: 1;
        padding: 0.375rem;
        background: rgba(255, 0, 64, 0.2);
        border: 1px solid rgba(255, 0, 64, 0.3);
        border-radius: 6px;
        color: var(--neon-red);
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .btn-close:hover {
        background: rgba(255, 0, 64, 0.3);
        transform: scale(1.1);
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Main Content
       ═══════════════════════════════════════════════════════════════════════════ */
    .main-content {
        position: relative;
        z-index: 1;
        padding: 2rem;
        max-width: 1800px;
        margin: 0 auto;
    }

    .tab-content {
        animation: fadeSlideIn 0.4s ease-out;
    }

    @keyframes fadeSlideIn {
        from { opacity: 0; transform: translateY(20px); }
        to { opacity: 1; transform: translateY(0); }
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Upload Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .upload-container {
        display: flex;
        flex-direction: column;
        gap: 2.5rem;
    }

    .drop-zone {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: center;
        min-height: 360px;
        border-radius: 24px;
        cursor: pointer;
        transition: all 0.4s ease;
        overflow: hidden;
    }

    .drop-zone-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
        transition: background 0.3s ease;
    }

    .drop-zone:hover .drop-zone-bg,
    .drop-zone.drag-over .drop-zone-bg {
        background: var(--bg-card-hover);
    }

    .drop-zone-grid {
        position: absolute;
        inset: 0;
        background-image: 
            linear-gradient(rgba(0, 240, 255, 0.03) 1px, transparent 1px),
            linear-gradient(90deg, rgba(0, 240, 255, 0.03) 1px, transparent 1px);
        background-size: 30px 30px;
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .drop-zone:hover .drop-zone-grid,
    .drop-zone.drag-over .drop-zone-grid {
        opacity: 1;
    }

    .drop-zone-border {
        position: absolute;
        inset: 0;
        border: 2px dashed rgba(0, 240, 255, 0.2);
        border-radius: 24px;
        transition: all 0.3s ease;
    }

    .drop-zone:hover .drop-zone-border,
    .drop-zone.drag-over .drop-zone-border {
        border-color: var(--neon-cyan);
        box-shadow: inset 0 0 60px rgba(0, 240, 255, 0.05);
    }

    .drop-zone-corners .corner {
        position: absolute;
        width: 24px;
        height: 24px;
        border: 2px solid transparent;
        transition: border-color 0.3s ease;
    }

    .drop-zone-corners .corner.tl { top: 16px; left: 16px; border-top-color: var(--neon-cyan); border-left-color: var(--neon-cyan); }
    .drop-zone-corners .corner.tr { top: 16px; right: 16px; border-top-color: var(--neon-cyan); border-right-color: var(--neon-cyan); }
    .drop-zone-corners .corner.bl { bottom: 16px; left: 16px; border-bottom-color: var(--neon-cyan); border-left-color: var(--neon-cyan); }
    .drop-zone-corners .corner.br { bottom: 16px; right: 16px; border-bottom-color: var(--neon-cyan); border-right-color: var(--neon-cyan); }

    .drop-zone:hover .drop-zone-corners .corner,
    .drop-zone.drag-over .drop-zone-corners .corner {
        border-color: var(--neon-cyan);
    }

    .drop-zone.uploading {
        cursor: default;
    }

    .drop-zone.uploading .drop-zone-border {
        border-style: solid;
        animation: borderGlow 2s ease-in-out infinite;
    }

    @keyframes borderGlow {
        0%, 100% { border-color: var(--neon-cyan); box-shadow: inset 0 0 30px rgba(0, 240, 255, 0.1); }
        50% { border-color: var(--neon-purple); box-shadow: inset 0 0 50px rgba(191, 90, 242, 0.15); }
    }

    .file-input {
        position: absolute;
        inset: 0;
        opacity: 0;
        cursor: pointer;
    }

    /* Drop Content */
    .drop-content {
        position: relative;
        z-index: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        text-align: center;
        padding: 3rem;
    }

    .drop-icon-container {
        position: relative;
        width: 120px;
        height: 120px;
        display: flex;
        align-items: center;
        justify-content: center;
        margin-bottom: 2rem;
    }

    .drop-icon-hexagon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 80px;
        height: 80px;
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.15), rgba(191, 90, 242, 0.15));
        clip-path: polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%);
        transition: all 0.3s ease;
    }

    .drop-zone:hover .drop-icon-hexagon {
        transform: scale(1.1);
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.25), rgba(191, 90, 242, 0.25));
    }

    :global(.drop-icon) {
        color: var(--neon-cyan);
        filter: drop-shadow(0 0 15px var(--neon-cyan));
    }

    .drop-icon-ring {
        position: absolute;
        border: 2px solid;
        border-radius: 50%;
        animation: iconRingPulse 3s ease-out infinite;
    }

    .drop-icon-ring.ring-1 {
        inset: 10px;
        border-color: rgba(0, 240, 255, 0.4);
        animation-delay: 0s;
    }

    .drop-icon-ring.ring-2 {
        inset: 0;
        border-color: rgba(191, 90, 242, 0.3);
        animation-delay: 1s;
    }

    .drop-icon-ring.ring-3 {
        inset: -10px;
        border-color: rgba(255, 45, 146, 0.2);
        animation-delay: 2s;
    }

    @keyframes iconRingPulse {
        0% { transform: scale(0.8); opacity: 0.8; }
        100% { transform: scale(1.5); opacity: 0; }
    }

    .drop-icon-particles .icon-particle {
        position: absolute;
        width: 4px;
        height: 4px;
        background: var(--neon-cyan);
        border-radius: 50%;
        animation: iconParticleOrbit 4s linear infinite;
        animation-delay: calc(var(--i) * -0.666s);
    }

    @keyframes iconParticleOrbit {
        0% { transform: rotate(0deg) translateX(50px) rotate(0deg); opacity: 0.8; }
        50% { opacity: 0.3; }
        100% { transform: rotate(360deg) translateX(50px) rotate(-360deg); opacity: 0.8; }
    }

    .drop-title {
        font-size: 1.75rem;
        font-weight: 700;
        margin: 0 0 0.75rem;
        color: var(--text-primary);
    }

    .drop-title-bracket {
        color: var(--neon-purple);
        font-weight: 400;
    }

    .drop-subtitle {
        font-size: 1rem;
        color: var(--text-secondary);
        margin: 0 0 1.5rem;
    }

    .file-types {
        display: flex;
        gap: 0.75rem;
    }

    .file-type {
        position: relative;
        padding: 0.5rem 1rem;
        background: rgba(0, 240, 255, 0.1);
        border: 1px solid rgba(0, 240, 255, 0.3);
        border-radius: 8px;
        overflow: hidden;
    }

    .file-ext {
        position: relative;
        z-index: 1;
        font-family: 'JetBrains Mono', monospace;
        font-size: 0.875rem;
        font-weight: 600;
        color: var(--neon-cyan);
    }

    .file-type-glow {
        position: absolute;
        inset: 0;
        background: radial-gradient(circle at center, rgba(0, 240, 255, 0.2), transparent);
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .file-type:hover .file-type-glow {
        opacity: 1;
    }

    /* Upload Progress */
    .upload-progress-container {
        position: relative;
        z-index: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 3rem;
    }

    .progress-ring-wrapper {
        position: relative;
        width: 160px;
        height: 160px;
        margin-bottom: 2rem;
    }

    .progress-ring-outer {
        position: absolute;
        inset: 0;
    }

    .progress-ring-outer svg {
        width: 100%;
        height: 100%;
        transform: rotate(-90deg);
    }

    .progress-track {
        fill: none;
        stroke: rgba(0, 240, 255, 0.1);
        stroke-width: 8;
    }

    .progress-bar {
        fill: none;
        stroke: url(#progressGradient);
        stroke-width: 8;
        stroke-linecap: round;
        stroke-dasharray: 339;
        transition: stroke-dashoffset 0.5s ease;
    }

    .progress-ring-inner {
        position: absolute;
        inset: 20px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: rgba(0, 240, 255, 0.05);
        border-radius: 50%;
        border: 1px solid rgba(0, 240, 255, 0.2);
    }

    .progress-value {
        display: flex;
        align-items: baseline;
    }

    .value-number {
        font-size: 2.5rem;
        font-weight: 700;
        color: var(--neon-cyan);
        text-shadow: 0 0 30px var(--neon-cyan-dim);
    }

    .value-percent {
        font-size: 1rem;
        color: var(--text-secondary);
        margin-left: 0.25rem;
    }

    .progress-ring-particles .ring-particle {
        position: absolute;
        top: 50%;
        left: 50%;
        width: 6px;
        height: 6px;
        background: var(--neon-cyan);
        border-radius: 50%;
        box-shadow: 0 0 10px var(--neon-cyan);
        animation: ringParticleOrbit 3s linear infinite;
        animation-delay: calc(var(--i) * -0.375s);
    }

    @keyframes ringParticleOrbit {
        0% { transform: rotate(0deg) translateX(75px); opacity: 0.8; }
        50% { opacity: 0.3; }
        100% { transform: rotate(360deg) translateX(75px); opacity: 0.8; }
    }

    .progress-info {
        text-align: center;
        margin-bottom: 2rem;
    }

    .phase-title {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 0.75rem;
        font-size: 1.25rem;
        font-weight: 700;
        letter-spacing: 0.1em;
        color: var(--text-primary);
        margin: 0 0 0.5rem;
    }

    .phase-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        color: var(--neon-cyan);
    }

    .phase-icon.loading {
        animation: iconSpin 2s linear infinite;
    }

    @keyframes iconSpin {
        0% { transform: rotate(0deg); }
        100% { transform: rotate(360deg); }
    }

    .phase-detail {
        font-size: 0.875rem;
        color: var(--text-secondary);
        margin: 0;
    }

    .progress-stages {
        display: flex;
        align-items: center;
        gap: 0.5rem;
    }

    .stage {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 0.5rem;
        padding: 1rem 1.25rem;
        background: rgba(255, 255, 255, 0.03);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        color: var(--text-muted);
        transition: all 0.3s ease;
    }

    .stage.active {
        background: rgba(0, 240, 255, 0.1);
        border-color: var(--neon-cyan);
        color: var(--neon-cyan);
    }

    .stage.complete {
        background: rgba(0, 255, 136, 0.1);
        border-color: var(--neon-green);
        color: var(--neon-green);
    }

    .stage-icon {
        display: flex;
        align-items: center;
        justify-content: center;
    }

    .stage-label {
        font-size: 0.75rem;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .stage-glow {
        position: absolute;
        inset: 0;
        border-radius: 12px;
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .stage.active .stage-glow {
        background: radial-gradient(circle at center, rgba(0, 240, 255, 0.15), transparent);
        opacity: 1;
        animation: stageGlowPulse 2s ease-in-out infinite;
    }

    @keyframes stageGlowPulse {
        0%, 100% { opacity: 0.5; }
        50% { opacity: 1; }
    }

    .stage-connector {
        position: relative;
        width: 40px;
        height: 2px;
    }

    .connector-line {
        position: absolute;
        inset: 0;
        background: var(--border-subtle);
        transition: background 0.3s ease;
    }

    .stage-connector.active .connector-line {
        background: var(--neon-cyan);
        box-shadow: 0 0 10px var(--neon-cyan-dim);
    }

    .connector-pulse {
        position: absolute;
        top: -2px;
        left: 0;
        width: 8px;
        height: 6px;
        background: var(--neon-cyan);
        border-radius: 3px;
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .stage-connector.active .connector-pulse {
        opacity: 1;
        animation: connectorPulse 1s linear infinite;
    }

    @keyframes connectorPulse {
        0% { left: 0; }
        100% { left: calc(100% - 8px); }
    }

    /* Feature Cards */
    .feature-cards {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
        gap: 1.5rem;
    }

    .feature-card {
        position: relative;
        padding: 1.75rem;
        border-radius: 16px;
        overflow: hidden;
        transition: all 0.4s ease;
    }

    .feature-card-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
        transition: background 0.3s ease;
    }

    .feature-card:hover .feature-card-bg {
        background: var(--bg-card-hover);
    }

    .feature-card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
        transition: border-color 0.3s ease;
    }

    .feature-card:hover .feature-card-border {
        border-color: var(--border-glow);
    }

    .feature-card:hover {
        transform: translateY(-8px);
    }

    .feature-icon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 56px;
        height: 56px;
        margin-bottom: 1.25rem;
        background: rgba(255, 255, 255, 0.05);
        border-radius: 14px;
        transition: all 0.3s ease;
    }

    .feature-cyan .feature-icon { color: var(--neon-cyan); border: 1px solid rgba(0, 240, 255, 0.2); }
    .feature-purple .feature-icon { color: var(--neon-purple); border: 1px solid rgba(191, 90, 242, 0.2); }
    .feature-pink .feature-icon { color: var(--neon-pink); border: 1px solid rgba(255, 45, 146, 0.2); }
    .feature-green .feature-icon { color: var(--neon-green); border: 1px solid rgba(0, 255, 136, 0.2); }

    .feature-icon-glow {
        position: absolute;
        inset: -10px;
        border-radius: 50%;
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .feature-cyan .feature-icon-glow { background: radial-gradient(circle, rgba(0, 240, 255, 0.3), transparent); }
    .feature-purple .feature-icon-glow { background: radial-gradient(circle, rgba(191, 90, 242, 0.3), transparent); }
    .feature-pink .feature-icon-glow { background: radial-gradient(circle, rgba(255, 45, 146, 0.3), transparent); }
    .feature-green .feature-icon-glow { background: radial-gradient(circle, rgba(0, 255, 136, 0.3), transparent); }

    .feature-card:hover .feature-icon-glow {
        opacity: 1;
    }

    .feature-title {
        position: relative;
        z-index: 1;
        font-size: 1.125rem;
        font-weight: 600;
        margin: 0 0 0.5rem;
        color: var(--text-primary);
    }

    .feature-desc {
        position: relative;
        z-index: 1;
        font-size: 0.875rem;
        color: var(--text-secondary);
        margin: 0;
        line-height: 1.5;
    }

    .feature-corner {
        position: absolute;
        width: 12px;
        height: 12px;
        border: 1px solid transparent;
        transition: border-color 0.3s ease;
    }

    .feature-corner.tl { top: 12px; left: 12px; border-top-color: inherit; border-left-color: inherit; }
    .feature-corner.br { bottom: 12px; right: 12px; border-bottom-color: inherit; border-right-color: inherit; }

    .feature-cyan:hover .feature-corner { border-color: var(--neon-cyan); }
    .feature-purple:hover .feature-corner { border-color: var(--neon-purple); }
    .feature-pink:hover .feature-corner { border-color: var(--neon-pink); }
    .feature-green:hover .feature-corner { border-color: var(--neon-green); }

    /* ═══════════════════════════════════════════════════════════════════════════
       Loading State
       ═══════════════════════════════════════════════════════════════════════════ */
    .loading-container {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 6rem;
    }

    .loading-spinner {
        position: relative;
        width: 100px;
        height: 100px;
        margin-bottom: 2rem;
    }

    .spinner-ring {
        position: absolute;
        border: 2px solid transparent;
        border-radius: 50%;
        animation: spinnerRotate linear infinite;
    }

    .spinner-ring.ring-1 {
        inset: 0;
        border-top-color: var(--neon-cyan);
        border-right-color: var(--neon-cyan);
        animation-duration: 1.5s;
    }

    .spinner-ring.ring-2 {
        inset: 10px;
        border-bottom-color: var(--neon-purple);
        border-left-color: var(--neon-purple);
        animation-duration: 2s;
        animation-direction: reverse;
    }

    .spinner-ring.ring-3 {
        inset: 20px;
        border-top-color: var(--neon-pink);
        animation-duration: 1s;
    }

    @keyframes spinnerRotate {
        0% { transform: rotate(0deg); }
        100% { transform: rotate(360deg); }
    }

    .spinner-core {
        position: absolute;
        inset: 30px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: rgba(0, 240, 255, 0.1);
        border-radius: 50%;
    }

    :global(.spinner-icon) {
        color: var(--neon-cyan);
        animation: spinnerIconPulse 1s ease-in-out infinite;
    }

    @keyframes spinnerIconPulse {
        0%, 100% { opacity: 1; transform: scale(1); }
        50% { opacity: 0.5; transform: scale(0.9); }
    }

    .loading-text {
        font-size: 1rem;
        color: var(--text-secondary);
    }

    .loading-dots::after {
        content: '';
        animation: loadingDots 1.5s infinite;
    }

    @keyframes loadingDots {
        0% { content: ''; }
        25% { content: '.'; }
        50% { content: '..'; }
        75% { content: '...'; }
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Empty State
       ═══════════════════════════════════════════════════════════════════════════ */
    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 6rem;
        text-align: center;
    }

    .empty-icon {
        position: relative;
        margin-bottom: 2rem;
    }

    .empty-icon-hex {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 100px;
        height: 100px;
        background: rgba(0, 240, 255, 0.1);
        clip-path: polygon(50% 0%, 100% 25%, 100% 75%, 50% 100%, 0% 75%, 0% 25%);
        color: var(--neon-cyan);
    }

    .empty-icon-ring {
        position: absolute;
        inset: -15px;
        border: 2px solid rgba(0, 240, 255, 0.2);
        border-radius: 50%;
        animation: emptyRingPulse 3s ease-out infinite;
    }

    @keyframes emptyRingPulse {
        0% { transform: scale(0.9); opacity: 0.8; }
        100% { transform: scale(1.3); opacity: 0; }
    }

    .empty-title {
        font-size: 1.5rem;
        font-weight: 600;
        margin: 0 0 0.5rem;
        color: var(--text-primary);
    }

    .empty-subtitle {
        font-size: 1rem;
        color: var(--text-secondary);
        margin: 0 0 2rem;
    }

    .btn-primary {
        position: relative;
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem 2rem;
        background: linear-gradient(135deg, var(--neon-cyan), var(--neon-purple));
        border: none;
        border-radius: 12px;
        color: var(--bg-dark);
        font-size: 1rem;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.3s ease;
        overflow: hidden;
    }

    .btn-primary:hover {
        transform: translateY(-3px);
        box-shadow: 0 10px 40px rgba(0, 240, 255, 0.3);
    }

    .btn-primary .btn-glow {
        position: absolute;
        inset: 0;
        background: linear-gradient(135deg, rgba(255, 255, 255, 0.2), transparent);
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .btn-primary:hover .btn-glow {
        opacity: 1;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Sessions Grid
       ═══════════════════════════════════════════════════════════════════════════ */
    .sessions-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
        gap: 1.5rem;
    }

    .session-card {
        position: relative;
        border-radius: 16px;
        overflow: hidden;
        cursor: pointer;
        transition: all 0.4s ease;
    }

    .session-card .card-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
        transition: background 0.3s ease;
    }

    .session-card:hover .card-bg {
        background: var(--bg-card-hover);
    }

    .session-card .card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
        transition: all 0.3s ease;
    }

    .session-card:hover .card-border {
        border-color: var(--border-glow);
    }

    .session-card.selected .card-border {
        border-color: var(--neon-cyan);
        box-shadow: 0 0 30px rgba(0, 240, 255, 0.15);
    }

    .session-card .card-glow {
        position: absolute;
        inset: 0;
        background: radial-gradient(circle at 50% 0%, rgba(0, 240, 255, 0.1), transparent 60%);
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .session-card:hover .card-glow {
        opacity: 1;
    }

    .session-card .card-scanlines {
        position: absolute;
        inset: 0;
        background: repeating-linear-gradient(
            0deg,
            transparent,
            transparent 2px,
            rgba(0, 240, 255, 0.01) 2px,
            rgba(0, 240, 255, 0.01) 4px
        );
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .session-card:hover .card-scanlines {
        opacity: 1;
    }

    .session-card:hover {
        transform: translateY(-8px);
    }

    .card-content {
        position: relative;
        z-index: 1;
        padding: 1.5rem;
    }

    .session-header {
        display: flex;
        align-items: flex-start;
        gap: 1rem;
        margin-bottom: 1rem;
    }

    .session-icon {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 44px;
        height: 44px;
        background: rgba(0, 240, 255, 0.1);
        border: 1px solid rgba(0, 240, 255, 0.2);
        border-radius: 10px;
        color: var(--neon-cyan);
        flex-shrink: 0;
    }

    .session-icon-pulse {
        position: absolute;
        inset: -4px;
        border: 1px solid var(--neon-cyan);
        border-radius: 14px;
        opacity: 0;
        animation: sessionPulse 2s ease-out infinite;
    }

    .session-card:hover .session-icon-pulse {
        opacity: 1;
    }

    @keyframes sessionPulse {
        0% { transform: scale(0.9); opacity: 0.6; }
        100% { transform: scale(1.2); opacity: 0; }
    }

    .session-info {
        flex: 1;
        min-width: 0;
    }

    .session-hostname {
        font-size: 1rem;
        font-weight: 600;
        margin: 0 0 0.25rem;
        color: var(--text-primary);
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .session-filename {
        font-size: 0.75rem;
        color: var(--text-muted);
        margin: 0;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }

    .session-meta {
        display: flex;
        align-items: center;
        gap: 1rem;
        margin-bottom: 1rem;
    }

    .meta-item {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        font-size: 0.75rem;
        color: var(--text-muted);
    }

    .session-status {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        padding: 0.25rem 0.625rem;
        border-radius: 6px;
        font-size: 0.625rem;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .session-status .status-dot {
        width: 6px;
        height: 6px;
        border-radius: 50%;
    }

    .session-status.status-completed {
        background: rgba(0, 255, 136, 0.1);
        color: var(--neon-green);
    }

    .session-status.status-completed .status-dot {
        background: var(--neon-green);
        box-shadow: 0 0 8px var(--neon-green);
    }

    .session-status.status-processing,
    .session-status.status-analyzing {
        background: rgba(0, 240, 255, 0.1);
        color: var(--neon-cyan);
    }

    .session-status.status-processing .status-dot,
    .session-status.status-analyzing .status-dot {
        background: var(--neon-cyan);
        box-shadow: 0 0 8px var(--neon-cyan);
        animation: statusPulse 1s ease-in-out infinite;
    }

    .session-status.status-failed {
        background: rgba(255, 0, 64, 0.1);
        color: var(--neon-red);
    }

    .session-status.status-failed .status-dot {
        background: var(--neon-red);
        box-shadow: 0 0 8px var(--neon-red);
    }

    .session-score {
        position: absolute;
        top: 1rem;
        right: 1rem;
        width: 70px;
        height: 70px;
    }

    .session-score .score-ring {
        position: absolute;
        inset: 0;
        transform: rotate(-90deg);
    }

    .session-score .score-track {
        fill: none;
        stroke: rgba(255, 255, 255, 0.05);
        stroke-width: 4;
    }

    .session-score .score-progress {
        fill: none;
        stroke: var(--score-color);
        stroke-width: 4;
        stroke-linecap: round;
        stroke-dasharray: 220;
        filter: drop-shadow(0 0 6px var(--score-color));
        transition: stroke-dashoffset 0.5s ease;
    }

    .session-score .score-center {
        position: absolute;
        inset: 0;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
    }

    .session-score .score-value {
        font-size: 1.25rem;
        font-weight: 700;
        color: var(--text-primary);
        line-height: 1;
    }

    .session-score .score-grade {
        font-size: 0.625rem;
        font-weight: 600;
        color: var(--score-color);
        text-transform: uppercase;
    }

    .session-actions {
        position: absolute;
        bottom: 1rem;
        right: 1rem;
    }

    .btn-delete {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 32px;
        height: 32px;
        background: rgba(255, 0, 64, 0.1);
        border: 1px solid rgba(255, 0, 64, 0.2);
        border-radius: 8px;
        color: var(--neon-red);
        cursor: pointer;
        opacity: 0;
        transition: all 0.3s ease;
    }

    .session-card:hover .btn-delete {
        opacity: 1;
    }

    .btn-delete:hover {
        background: rgba(255, 0, 64, 0.2);
        transform: scale(1.1);
    }

    .card-corner {
        position: absolute;
        width: 10px;
        height: 10px;
        border: 1px solid transparent;
        transition: border-color 0.3s ease;
    }

    .card-corner.tl { top: 8px; left: 8px; border-top-color: inherit; border-left-color: inherit; }
    .card-corner.tr { top: 8px; right: 8px; border-top-color: inherit; border-right-color: inherit; }
    .card-corner.bl { bottom: 8px; left: 8px; border-bottom-color: inherit; border-left-color: inherit; }
    .card-corner.br { bottom: 8px; right: 8px; border-bottom-color: inherit; border-right-color: inherit; }

    .session-card:hover .card-corner {
        border-color: var(--neon-cyan);
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Analysis View
       ═══════════════════════════════════════════════════════════════════════════ */
    .analysis-view {
        display: flex;
        flex-direction: column;
        gap: 2rem;
    }

    .overview-section {
        display: grid;
        gap: 1.5rem;
    }

    /* Device Card */
    .device-card {
        position: relative;
        padding: 1.75rem;
        border-radius: 16px;
        overflow: hidden;
    }

    .device-card-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
    }

    .device-card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .device-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        gap: 1rem;
        margin-bottom: 1.5rem;
    }

    .device-icon {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 60px;
        height: 60px;
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.15), rgba(191, 90, 242, 0.15));
        border-radius: 14px;
        color: var(--neon-cyan);
    }

    .device-icon-ring {
        position: absolute;
        inset: -4px;
        border: 1px solid rgba(0, 240, 255, 0.3);
        border-radius: 18px;
        animation: deviceRingPulse 3s ease-out infinite;
    }

    @keyframes deviceRingPulse {
        0% { opacity: 0.8; transform: scale(1); }
        100% { opacity: 0; transform: scale(1.2); }
    }

    .device-info {
        flex: 1;
    }

    .device-hostname {
        font-size: 1.5rem;
        font-weight: 700;
        margin: 0 0 0.375rem;
        color: var(--text-primary);
    }

    .device-model {
        display: flex;
        gap: 0.5rem;
        margin: 0;
    }

    .model-badge,
    .serial-badge {
        padding: 0.25rem 0.625rem;
        background: rgba(255, 255, 255, 0.05);
        border-radius: 4px;
        font-size: 0.75rem;
        color: var(--text-secondary);
    }

    .device-status {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.5rem 1rem;
        border-radius: 8px;
        font-size: 0.625rem;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.1em;
    }

    .device-status.online {
        background: rgba(0, 255, 136, 0.1);
        border: 1px solid rgba(0, 255, 136, 0.3);
        color: var(--neon-green);
    }

    .device-status .status-indicator {
        width: 8px;
        height: 8px;
        background: currentColor;
        border-radius: 50%;
        box-shadow: 0 0 10px currentColor;
        animation: statusPulse 2s ease-in-out infinite;
    }

    .device-details {
        position: relative;
        z-index: 1;
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
        gap: 1rem;
    }

    .detail-item {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 10px;
        border: 1px solid var(--border-subtle);
    }

    .detail-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 36px;
        height: 36px;
        background: rgba(0, 240, 255, 0.1);
        border-radius: 8px;
        color: var(--neon-cyan);
    }

    .detail-content {
        display: flex;
        flex-direction: column;
        gap: 0.125rem;
    }

    .detail-label {
        font-size: 0.625rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .detail-value {
        font-size: 0.875rem;
        font-weight: 500;
        color: var(--text-primary);
    }

    /* Score Dashboard */
    .score-dashboard {
        display: grid;
        grid-template-columns: auto 1fr;
        gap: 2rem;
        padding: 2rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .main-score {
        display: flex;
        flex-direction: column;
        align-items: center;
    }

    .main-score-container {
        position: relative;
        width: 160px;
        height: 160px;
    }

    .score-ring-svg {
        position: absolute;
        inset: 0;
        transform: rotate(-90deg);
    }

    .score-track-main {
        fill: none;
        stroke: rgba(255, 255, 255, 0.05);
        stroke-width: 8;
    }

    .score-progress-main {
        fill: none;
        stroke: url(#scoreGradient);
        stroke-width: 8;
        stroke-linecap: round;
        stroke-dasharray: 389;
        filter: drop-shadow(0 0 8px var(--score-color));
        transition: stroke-dashoffset 1s ease;
    }

    .score-center-main {
        position: absolute;
        inset: 0;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
    }

    .score-number {
        font-size: 3rem;
        font-weight: 700;
        color: var(--text-primary);
        line-height: 1;
        text-shadow: 0 0 30px var(--score-color);
    }

    .score-grade-label {
        font-size: 1rem;
        font-weight: 700;
        color: var(--score-color);
        margin-top: 0.25rem;
    }

    .score-particles .score-particle {
        position: absolute;
        top: 50%;
        left: 50%;
        width: 4px;
        height: 4px;
        background: var(--score-color);
        border-radius: 50%;
        animation: scoreParticleOrbit 5s linear infinite;
        animation-delay: calc(var(--i) * -0.417s);
    }

    @keyframes scoreParticleOrbit {
        0% { transform: rotate(0deg) translateX(85px); opacity: 0.6; }
        50% { opacity: 0.2; }
        100% { transform: rotate(360deg) translateX(85px); opacity: 0.6; }
    }

    .score-title {
        font-size: 0.75rem;
        font-weight: 600;
        color: var(--text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.1em;
        margin-top: 1rem;
    }

    .dimension-scores {
        display: grid;
        grid-template-columns: repeat(2, 1fr);
        gap: 1rem;
    }

    .dimension-card {
        position: relative;
        padding: 1.25rem;
        border-radius: 12px;
        overflow: hidden;
    }

    .dimension-card-bg {
        position: absolute;
        inset: 0;
        background: rgba(0, 0, 0, 0.2);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
    }

    .dimension-icon {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 40px;
        height: 40px;
        background: rgba(255, 255, 255, 0.05);
        border-radius: 10px;
        margin-bottom: 0.75rem;
    }

    .dim-pink .dimension-icon { color: var(--neon-pink); border: 1px solid rgba(255, 45, 146, 0.2); }
    .dim-cyan .dimension-icon { color: var(--neon-cyan); border: 1px solid rgba(0, 240, 255, 0.2); }
    .dim-green .dimension-icon { color: var(--neon-green); border: 1px solid rgba(0, 255, 136, 0.2); }
    .dim-purple .dimension-icon { color: var(--neon-purple); border: 1px solid rgba(191, 90, 242, 0.2); }

    .dimension-info {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: baseline;
        gap: 0.5rem;
        margin-bottom: 0.75rem;
    }

    .dimension-value {
        font-size: 1.75rem;
        font-weight: 700;
        color: var(--text-primary);
    }

    .dimension-label {
        font-size: 0.75rem;
        color: var(--text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .dimension-bar {
        position: relative;
        z-index: 1;
        height: 6px;
        border-radius: 3px;
        overflow: hidden;
    }

    .bar-track {
        position: absolute;
        inset: 0;
        background: rgba(255, 255, 255, 0.1);
    }

    .bar-fill {
        position: absolute;
        top: 0;
        left: 0;
        height: 100%;
        border-radius: 3px;
        transition: width 1s ease;
    }

    .dim-pink .bar-fill { background: var(--neon-pink); }
    .dim-cyan .bar-fill { background: var(--neon-cyan); }
    .dim-green .bar-fill { background: var(--neon-green); }
    .dim-purple .bar-fill { background: var(--neon-purple); }

    .bar-glow {
        position: absolute;
        top: -2px;
        left: 0;
        height: 10px;
        filter: blur(4px);
        opacity: 0.5;
    }

    .dim-pink .bar-glow { background: var(--neon-pink); }
    .dim-cyan .bar-glow { background: var(--neon-cyan); }
    .dim-green .bar-glow { background: var(--neon-green); }
    .dim-purple .bar-glow { background: var(--neon-purple); }

    /* ═══════════════════════════════════════════════════════════════════════════
       Findings Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .findings-section {
        padding: 1.5rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .findings-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 1rem;
        margin-bottom: 1.5rem;
        flex-wrap: wrap;
    }

    .findings-title {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        color: var(--neon-yellow);
    }

    .findings-title h3 {
        font-size: 1.25rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .findings-count {
        padding: 0.25rem 0.75rem;
        background: rgba(255, 204, 0, 0.1);
        border-radius: 12px;
        font-size: 0.75rem;
        color: var(--neon-yellow);
    }

    .findings-filters {
        display: flex;
        gap: 1rem;
    }

    .filter-select,
    .search-input {
        padding: 0.625rem 1rem;
        background: rgba(0, 0, 0, 0.2);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        color: var(--text-primary);
        font-size: 0.875rem;
        transition: all 0.2s ease;
    }

    .filter-select:focus,
    .search-input:focus {
        outline: none;
        border-color: var(--border-glow);
    }

    .search-input {
        min-width: 200px;
    }

    .findings-grid {
        display: grid;
        gap: 1rem;
    }

    .finding-card {
        position: relative;
        padding: 1.25rem;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 12px;
        transition: all 0.3s ease;
    }

    .finding-card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        transition: border-color 0.3s ease;
    }

    .finding-card.severity-critical .finding-card-border { border-left: 3px solid var(--neon-red); }
    .finding-card.severity-high .finding-card-border { border-left: 3px solid var(--neon-orange); }
    .finding-card.severity-medium .finding-card-border { border-left: 3px solid var(--neon-yellow); }
    .finding-card.severity-low .finding-card-border { border-left: 3px solid var(--neon-cyan); }
    .finding-card.severity-info .finding-card-border { border-left: 3px solid var(--neon-purple); }

    .finding-card:hover {
        transform: translateX(4px);
    }

    .finding-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        margin-bottom: 0.5rem;
    }

    .finding-severity {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        padding: 0.25rem 0.625rem;
        border-radius: 6px;
        font-size: 0.625rem;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .finding-card.severity-critical .finding-severity { background: rgba(255, 0, 64, 0.15); color: var(--neon-red); }
    .finding-card.severity-high .finding-severity { background: rgba(255, 149, 0, 0.15); color: var(--neon-orange); }
    .finding-card.severity-medium .finding-severity { background: rgba(255, 204, 0, 0.15); color: var(--neon-yellow); }
    .finding-card.severity-low .finding-severity { background: rgba(0, 240, 255, 0.15); color: var(--neon-cyan); }
    .finding-card.severity-info .finding-severity { background: rgba(191, 90, 242, 0.15); color: var(--neon-purple); }

    .finding-expand {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 28px;
        height: 28px;
        background: rgba(255, 255, 255, 0.05);
        border: 1px solid var(--border-subtle);
        border-radius: 6px;
        color: var(--text-secondary);
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .finding-expand:hover {
        background: rgba(255, 255, 255, 0.1);
        color: var(--text-primary);
    }

    .finding-title {
        font-size: 1rem;
        font-weight: 600;
        margin: 0 0 0.375rem;
        color: var(--text-primary);
    }

    .finding-category {
        font-size: 0.75rem;
        color: var(--text-muted);
        margin: 0;
    }

    .finding-details {
        margin-top: 1rem;
        padding-top: 1rem;
        border-top: 1px solid var(--border-subtle);
    }

    .finding-description {
        font-size: 0.875rem;
        color: var(--text-secondary);
        margin: 0 0 1rem;
        line-height: 1.6;
    }

    .finding-recommendation {
        padding: 0.75rem 1rem;
        background: rgba(0, 255, 136, 0.05);
        border: 1px solid rgba(0, 255, 136, 0.2);
        border-radius: 8px;
    }

    .rec-label {
        display: block;
        font-size: 0.625rem;
        font-weight: 600;
        color: var(--neon-green);
        text-transform: uppercase;
        letter-spacing: 0.05em;
        margin-bottom: 0.25rem;
    }

    .rec-text {
        font-size: 0.875rem;
        color: var(--text-secondary);
        line-height: 1.5;
    }

    /* Pagination */
    .pagination {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 1rem;
        margin-top: 1.5rem;
        padding-top: 1.5rem;
        border-top: 1px solid var(--border-subtle);
    }

    .page-btn {
        padding: 0.625rem 1.25rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        color: var(--text-secondary);
        font-size: 0.875rem;
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .page-btn:hover:not(:disabled) {
        background: var(--bg-card-hover);
        border-color: var(--border-glow);
        color: var(--neon-cyan);
    }

    .page-btn:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }

    .page-info {
        font-size: 0.875rem;
        color: var(--text-secondary);
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Export Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .export-section {
        padding: 1.5rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .export-title {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        font-size: 1rem;
        font-weight: 600;
        margin: 0 0 1.25rem;
        color: var(--text-primary);
    }

    .export-title :global(svg) {
        color: var(--neon-cyan);
    }

    .export-buttons {
        display: flex;
        gap: 0.75rem;
        flex-wrap: wrap;
    }

    .export-btn {
        position: relative;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.75rem 1.25rem;
        background: rgba(0, 240, 255, 0.1);
        border: 1px solid rgba(0, 240, 255, 0.2);
        border-radius: 10px;
        color: var(--neon-cyan);
        font-size: 0.875rem;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.3s ease;
        overflow: hidden;
    }

    .export-btn:hover {
        background: rgba(0, 240, 255, 0.2);
        transform: translateY(-2px);
    }

    .export-btn-glow {
        position: absolute;
        inset: 0;
        background: radial-gradient(circle at center, rgba(0, 240, 255, 0.2), transparent);
        opacity: 0;
        transition: opacity 0.3s ease;
    }

    .export-btn:hover .export-btn-glow {
        opacity: 1;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Compare Tab
       ═══════════════════════════════════════════════════════════════════════════ */
    .compare-container {
        display: flex;
        flex-direction: column;
        gap: 2rem;
    }

    .compare-header {
        display: flex;
        flex-direction: column;
        align-items: center;
        text-align: center;
    }

    .compare-icon {
        position: relative;
        display: flex;
        align-items: center;
        justify-content: center;
        width: 80px;
        height: 80px;
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.15), rgba(191, 90, 242, 0.15));
        border-radius: 20px;
        color: var(--neon-cyan);
        margin-bottom: 1.5rem;
    }

    .compare-icon-ring {
        position: absolute;
        inset: -8px;
        border: 2px solid rgba(0, 240, 255, 0.2);
        border-radius: 28px;
        animation: compareRingPulse 3s ease-out infinite;
    }

    @keyframes compareRingPulse {
        0% { transform: scale(0.9); opacity: 0.8; }
        100% { transform: scale(1.2); opacity: 0; }
    }

    .compare-header h2 {
        font-size: 1.75rem;
        font-weight: 700;
        margin: 0 0 0.5rem;
        color: var(--text-primary);
    }

    .compare-header p {
        font-size: 1rem;
        color: var(--text-secondary);
        margin: 0;
    }

    .compare-selectors {
        display: flex;
        align-items: flex-end;
        gap: 1rem;
        flex-wrap: wrap;
        justify-content: center;
    }

    .selector-card {
        flex: 1;
        min-width: 280px;
        max-width: 400px;
    }

    .selector-label {
        display: block;
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
        margin-bottom: 0.5rem;
    }

    .selector-select {
        width: 100%;
        padding: 1rem 1.25rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        color: var(--text-primary);
        font-size: 0.875rem;
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .selector-select:focus {
        outline: none;
        border-color: var(--border-glow);
    }

    .compare-arrow {
        display: flex;
        align-items: center;
        justify-content: center;
        padding-bottom: 1rem;
        color: var(--text-muted);
    }

    .btn-compare {
        position: relative;
        display: flex;
        align-items: center;
        gap: 0.625rem;
        padding: 1rem 2rem;
        background: linear-gradient(135deg, var(--neon-purple), var(--neon-cyan));
        border: none;
        border-radius: 12px;
        color: var(--bg-dark);
        font-size: 0.875rem;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.3s ease;
        overflow: hidden;
    }

    .btn-compare:hover:not(:disabled) {
        transform: translateY(-3px);
        box-shadow: 0 10px 40px rgba(139, 92, 246, 0.3);
    }

    .btn-compare:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }

    :global(.spin) {
        animation: spin 1s linear infinite;
    }

    @keyframes spin {
        0% { transform: rotate(0deg); }
        100% { transform: rotate(360deg); }
    }

    .compare-empty {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 4rem;
        color: var(--text-muted);
    }

    .compare-empty :global(svg) {
        margin-bottom: 1rem;
        opacity: 0.5;
    }

    .comparison-results {
        display: flex;
        flex-direction: column;
        gap: 1.5rem;
    }

    .result-summary {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(160px, 1fr));
        gap: 1rem;
    }

    .summary-stat {
        padding: 1.5rem;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        text-align: center;
    }

    .stat-value {
        display: block;
        font-size: 2.25rem;
        font-weight: 700;
        margin-bottom: 0.375rem;
    }

    .summary-stat.new .stat-value { color: var(--neon-red); }
    .summary-stat.resolved .stat-value { color: var(--neon-green); }
    .summary-stat.delta.positive .stat-value { color: var(--neon-green); }
    .summary-stat.delta.negative .stat-value { color: var(--neon-red); }

    .stat-label {
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       System Issues Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .system-issues-section {
        margin-bottom: 1.5rem;
    }

    .issues-panel {
        position: relative;
        border-radius: 16px;
        overflow: hidden;
    }

    .issues-panel-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
    }

    .issues-panel-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .issues-panel:not(.empty) .issues-panel-border {
        border-left: 3px solid var(--neon-yellow);
    }

    .issues-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 1.25rem 1.5rem;
        border-bottom: 1px solid var(--border-subtle);
    }

    .issues-title {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .issues-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 40px;
        height: 40px;
        background: rgba(0, 255, 136, 0.1);
        border: 1px solid rgba(0, 255, 136, 0.2);
        border-radius: 10px;
        color: var(--neon-green);
    }

    .issues-icon.alert {
        background: rgba(255, 204, 0, 0.1);
        border-color: rgba(255, 204, 0, 0.3);
        color: var(--neon-yellow);
        animation: issueIconPulse 2s ease-in-out infinite;
    }

    @keyframes issueIconPulse {
        0%, 100% { box-shadow: 0 0 0 0 rgba(255, 204, 0, 0.4); }
        50% { box-shadow: 0 0 0 8px rgba(255, 204, 0, 0); }
    }

    .issues-title h3 {
        font-size: 1.125rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .issues-count-badge {
        padding: 0.25rem 0.75rem;
        background: rgba(255, 204, 0, 0.15);
        border: 1px solid rgba(255, 204, 0, 0.3);
        border-radius: 12px;
        font-size: 0.75rem;
        font-weight: 600;
        color: var(--neon-yellow);
    }

    .issues-content {
        position: relative;
        z-index: 1;
        padding: 1.5rem;
    }

    .issues-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
        gap: 1rem;
    }

    .issue-card {
        position: relative;
        padding: 1.25rem;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 12px;
        transition: all 0.3s ease;
    }

    .issue-card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
        transition: border-color 0.3s ease;
    }

    .issue-card.severity-critical .issue-card-border { border-left: 3px solid var(--neon-red); }
    .issue-card.severity-high .issue-card-border { border-left: 3px solid var(--neon-orange); }
    .issue-card.severity-medium .issue-card-border { border-left: 3px solid var(--neon-yellow); }
    .issue-card.severity-low .issue-card-border { border-left: 3px solid var(--neon-cyan); }

    .issue-card:hover {
        transform: translateY(-2px);
    }

    .issue-card:hover .issue-card-border {
        border-color: var(--border-glow);
    }

    .issue-header {
        display: flex;
        align-items: center;
        gap: 0.625rem;
        margin-bottom: 0.5rem;
    }

    .issue-severity-dot {
        width: 10px;
        height: 10px;
        border-radius: 50%;
        flex-shrink: 0;
    }

    .issue-severity-dot.critical { background: var(--neon-red); box-shadow: 0 0 10px var(--neon-red); }
    .issue-severity-dot.high { background: var(--neon-orange); box-shadow: 0 0 10px var(--neon-orange); }
    .issue-severity-dot.medium { background: var(--neon-yellow); box-shadow: 0 0 10px var(--neon-yellow); }
    .issue-severity-dot.low { background: var(--neon-cyan); box-shadow: 0 0 10px var(--neon-cyan); }

    .issue-title-text {
        font-size: 0.9375rem;
        font-weight: 600;
        color: var(--text-primary);
        flex: 1;
    }

    .issue-count-badge {
        padding: 0.125rem 0.5rem;
        background: rgba(255, 255, 255, 0.1);
        border-radius: 4px;
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--text-secondary);
    }

    .issue-category-tag {
        display: inline-block;
        padding: 0.25rem 0.625rem;
        background: rgba(255, 255, 255, 0.05);
        border-radius: 4px;
        font-size: 0.6875rem;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
        margin-bottom: 0.625rem;
    }

    .issue-description {
        font-size: 0.8125rem;
        color: var(--text-secondary);
        margin: 0;
        line-height: 1.5;
    }

    .issues-empty {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 3rem;
        color: var(--neon-green);
    }

    .issues-empty p {
        margin: 1rem 0 0;
        color: var(--text-secondary);
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Resource Metrics Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .resource-metrics-section {
        margin-bottom: 1.5rem;
    }

    .section-header-bar {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        margin-bottom: 1.25rem;
    }

    .section-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 36px;
        height: 36px;
        background: rgba(0, 240, 255, 0.1);
        border: 1px solid rgba(0, 240, 255, 0.2);
        border-radius: 8px;
        color: var(--neon-cyan);
    }

    .section-header-bar h3 {
        font-size: 1.125rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .metrics-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
        gap: 1rem;
    }

    .metric-card {
        position: relative;
        padding: 1.25rem;
        border-radius: 12px;
        overflow: hidden;
    }

    .metric-card-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
        border: 1px solid var(--border-subtle);
        border-radius: 12px;
    }

    .metric-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.75rem;
        color: var(--text-secondary);
        margin-bottom: 0.75rem;
    }

    .metric-header :global(svg) {
        color: var(--neon-cyan);
    }

    .metric-value-large {
        position: relative;
        z-index: 1;
        font-size: 1.75rem;
        font-weight: 700;
        color: var(--text-primary);
        margin-bottom: 0.25rem;
    }

    .metric-subtext {
        position: relative;
        z-index: 1;
        font-size: 0.6875rem;
        color: var(--text-muted);
        margin-bottom: 0.75rem;
    }

    .metric-bar-container {
        position: relative;
        z-index: 1;
        height: 6px;
        border-radius: 3px;
        overflow: hidden;
    }

    .metric-bar-track {
        position: absolute;
        inset: 0;
        background: rgba(255, 255, 255, 0.1);
    }

    .metric-bar-fill {
        position: absolute;
        top: 0;
        left: 0;
        height: 100%;
        background: var(--neon-cyan);
        border-radius: 3px;
        transition: width 0.5s ease;
        box-shadow: 0 0 10px var(--neon-cyan-dim);
    }

    .metric-bar-fill.warning {
        background: var(--neon-yellow);
        box-shadow: 0 0 10px rgba(255, 204, 0, 0.5);
    }

    .metric-bar-fill.critical {
        background: var(--neon-red);
        box-shadow: 0 0 10px var(--neon-red-dim);
        animation: criticalPulse 1s ease-in-out infinite;
    }

    @keyframes criticalPulse {
        0%, 100% { opacity: 1; }
        50% { opacity: 0.7; }
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       CLI Analysis Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .cli-analysis-section {
        margin-bottom: 1.5rem;
    }

    .cli-section-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        margin-bottom: 1.5rem;
    }

    .cli-header-left {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .cli-header-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 44px;
        height: 44px;
        background: linear-gradient(135deg, rgba(0, 240, 255, 0.15), rgba(191, 90, 242, 0.15));
        border-radius: 12px;
        color: var(--neon-cyan);
    }

    .cli-section-header h3 {
        font-size: 1.25rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .cli-header-badge {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        padding: 0.5rem 1rem;
        background: rgba(0, 255, 136, 0.1);
        border: 1px solid rgba(0, 255, 136, 0.3);
        border-radius: 20px;
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--neon-green);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .cli-row-main,
    .cli-row-secondary,
    .cli-row-tertiary {
        display: grid;
        gap: 1.25rem;
        margin-bottom: 1.25rem;
    }

    .cli-row-main {
        grid-template-columns: repeat(auto-fit, minmax(400px, 1fr));
    }

    .cli-row-secondary {
        grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    }

    .cli-row-tertiary {
        grid-template-columns: repeat(auto-fit, minmax(350px, 1fr));
    }

    .cli-card {
        position: relative;
        border-radius: 14px;
        overflow: hidden;
    }

    .cli-card-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
    }

    .cli-card-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 14px;
        transition: border-color 0.3s ease;
    }

    .cli-card:hover .cli-card-border {
        border-color: var(--border-glow);
    }

    .cli-card-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem 1.25rem;
        border-bottom: 1px solid var(--border-subtle);
    }

    .cli-card-header h4 {
        flex: 1;
        font-size: 0.9375rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .cli-card-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 36px;
        height: 36px;
        border-radius: 10px;
    }

    .cli-card-icon.sessions { background: rgba(0, 240, 255, 0.1); color: var(--neon-cyan); }
    .cli-card-icon.ha { background: rgba(191, 90, 242, 0.1); color: var(--neon-purple); }
    .cli-card-icon.policies { background: rgba(0, 255, 136, 0.1); color: var(--neon-green); }
    .cli-card-icon.traffic { background: rgba(255, 204, 0, 0.1); color: var(--neon-yellow); }
    .cli-card-icon.environmental { background: rgba(255, 149, 0, 0.1); color: var(--neon-orange); }
    .cli-card-icon.admins { background: rgba(255, 45, 146, 0.1); color: var(--neon-pink); }
    .cli-card-icon.interfaces { background: rgba(0, 240, 255, 0.1); color: var(--neon-cyan); }

    .cli-card-body {
        position: relative;
        z-index: 1;
        padding: 1.25rem;
    }

    /* Session Stats */
    .session-hero {
        text-align: center;
        margin-bottom: 1.5rem;
    }

    .hero-value {
        font-size: 2.5rem;
        font-weight: 700;
        color: var(--neon-cyan);
        text-shadow: 0 0 30px var(--neon-cyan-dim);
    }

    .hero-label {
        font-size: 0.75rem;
        color: var(--text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.1em;
        margin-bottom: 0.75rem;
    }

    .hero-progress {
        position: relative;
        height: 8px;
        background: rgba(255, 255, 255, 0.1);
        border-radius: 4px;
        overflow: hidden;
        margin-bottom: 0.5rem;
    }

    .hero-progress-track {
        position: absolute;
        inset: 0;
    }

    .hero-progress-fill {
        position: absolute;
        top: 0;
        left: 0;
        height: 100%;
        background: linear-gradient(90deg, var(--neon-cyan), var(--neon-purple));
        border-radius: 4px;
        transition: width 0.5s ease;
        box-shadow: 0 0 15px var(--neon-cyan-dim);
    }

    .hero-subtext {
        font-size: 0.6875rem;
        color: var(--text-muted);
    }

    .session-stats-grid {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 0.75rem;
    }

    .stat-item {
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 0.75rem;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 8px;
    }

    .stat-dot {
        width: 8px;
        height: 8px;
        border-radius: 50%;
        margin-bottom: 0.5rem;
    }

    .stat-item.tcp .stat-dot { background: var(--neon-cyan); box-shadow: 0 0 8px var(--neon-cyan); }
    .stat-item.udp .stat-dot { background: var(--neon-purple); box-shadow: 0 0 8px var(--neon-purple); }
    .stat-item.cps .stat-dot { background: var(--neon-green); box-shadow: 0 0 8px var(--neon-green); }
    .stat-item.throughput .stat-dot { background: var(--neon-yellow); box-shadow: 0 0 8px var(--neon-yellow); }

    .stat-item .stat-value {
        font-size: 1.125rem;
        font-weight: 600;
        color: var(--text-primary);
    }

    .stat-item .stat-label {
        font-size: 0.625rem;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    /* HA Status */
    .ha-status-badge {
        padding: 0.25rem 0.625rem;
        border-radius: 6px;
        font-size: 0.5625rem;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.1em;
    }

    .ha-status-badge.enabled {
        background: rgba(0, 255, 136, 0.15);
        color: var(--neon-green);
    }

    .ha-status-badge:not(.enabled) {
        background: rgba(255, 255, 255, 0.1);
        color: var(--text-muted);
    }

    .ha-visual {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 1rem;
        margin-bottom: 1.5rem;
    }

    .ha-node {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 0.375rem;
    }

    .ha-node-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 56px;
        height: 56px;
        background: rgba(255, 255, 255, 0.05);
        border: 2px solid var(--border-subtle);
        border-radius: 12px;
        color: var(--text-secondary);
        transition: all 0.3s ease;
    }

    .ha-node-icon.active {
        background: rgba(0, 255, 136, 0.1);
        border-color: var(--neon-green);
        color: var(--neon-green);
        box-shadow: 0 0 20px rgba(0, 255, 136, 0.2);
    }

    .ha-node-icon.connected {
        border-color: var(--neon-cyan);
    }

    .ha-node-label {
        font-size: 0.625rem;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .ha-node-state {
        padding: 0.25rem 0.5rem;
        border-radius: 4px;
        font-size: 0.6875rem;
        font-weight: 600;
        text-transform: capitalize;
    }

    .ha-node-state.active {
        background: rgba(0, 255, 136, 0.15);
        color: var(--neon-green);
    }

    .ha-node-state:not(.active) {
        background: rgba(255, 255, 255, 0.1);
        color: var(--text-secondary);
    }

    .ha-links {
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }

    .ha-link {
        display: flex;
        align-items: center;
        gap: 0.5rem;
    }

    .link-label {
        font-size: 0.5625rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
        min-width: 24px;
    }

    .link-line {
        width: 60px;
        height: 3px;
        background: var(--border-subtle);
        border-radius: 2px;
        position: relative;
        overflow: hidden;
    }

    .ha-link.up .link-line {
        background: var(--neon-green);
        box-shadow: 0 0 10px var(--neon-green-dim);
    }

    .link-pulse {
        position: absolute;
        top: 0;
        left: -20px;
        width: 20px;
        height: 100%;
        background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.5), transparent);
        opacity: 0;
    }

    .ha-link.up .link-pulse {
        opacity: 1;
        animation: linkPulse 2s linear infinite;
    }

    @keyframes linkPulse {
        0% { left: -20px; }
        100% { left: 100%; }
    }

    .ha-status-row {
        display: flex;
        justify-content: center;
        gap: 1.5rem;
    }

    .ha-status-item {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        font-size: 0.6875rem;
        color: var(--text-secondary);
    }

    .ha-dot {
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: var(--neon-red);
    }

    .ha-dot.ok {
        background: var(--neon-green);
        box-shadow: 0 0 8px var(--neon-green);
    }

    .ha-disabled {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 2rem;
        color: var(--text-muted);
    }

    .ha-disabled p {
        margin: 1rem 0 0;
        font-size: 0.875rem;
    }

    /* Policy Stats */
    .policy-hero {
        text-align: center;
        margin-bottom: 1.25rem;
    }

    .policy-total {
        font-size: 2.25rem;
        font-weight: 700;
        color: var(--neon-green);
        text-shadow: 0 0 20px var(--neon-green-dim);
    }

    .policy-label {
        font-size: 0.6875rem;
        color: var(--text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.1em;
    }

    .policy-breakdown {
        display: flex;
        justify-content: center;
        gap: 1.5rem;
    }

    .policy-item {
        display: flex;
        align-items: center;
        gap: 0.375rem;
    }

    .policy-item.allow { color: var(--neon-green); }
    .policy-item.deny { color: var(--neon-red); }
    .policy-item.disabled { color: var(--text-muted); }
    .policy-item.disabled.warn { color: var(--neon-yellow); }

    .policy-count {
        font-size: 1.125rem;
        font-weight: 600;
    }

    .policy-type {
        font-size: 0.6875rem;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    /* Traffic Stats */
    .traffic-grid {
        display: grid;
        grid-template-columns: repeat(2, 1fr);
        gap: 0.75rem;
    }

    .traffic-stat {
        padding: 1rem;
        background: rgba(0, 0, 0, 0.2);
        border-radius: 8px;
        text-align: center;
    }

    .traffic-stat.warn {
        background: rgba(255, 204, 0, 0.1);
    }

    .traffic-stat.threats.warn {
        background: rgba(255, 0, 64, 0.1);
    }

    .traffic-value {
        font-size: 1.375rem;
        font-weight: 600;
        color: var(--text-primary);
    }

    .traffic-stat.warn .traffic-value {
        color: var(--neon-yellow);
    }

    .traffic-stat.threats.warn .traffic-value {
        color: var(--neon-red);
    }

    .traffic-label {
        font-size: 0.625rem;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    /* Environmental */
    .temp-display {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 2rem;
        margin-bottom: 1rem;
    }

    .temp-gauge {
        text-align: center;
    }

    .temp-value {
        font-size: 2rem;
        font-weight: 700;
        color: var(--neon-cyan);
    }

    .temp-value.warn {
        color: var(--neon-orange);
    }

    .temp-label {
        font-size: 0.625rem;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .temp-max {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 0.25rem;
    }

    .temp-max-label {
        font-size: 0.625rem;
        color: var(--text-muted);
        text-transform: uppercase;
    }

    .temp-max-value {
        font-size: 1rem;
        font-weight: 600;
        color: var(--text-primary);
    }

    .temp-max-value.warn {
        color: var(--neon-orange);
    }

    .hw-status-grid {
        display: flex;
        justify-content: center;
        gap: 2rem;
    }

    .hw-item {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        color: var(--text-secondary);
    }

    .hw-count {
        font-weight: 600;
    }

    .hw-count.ok {
        color: var(--neon-green);
    }

    .hw-count.error {
        color: var(--neon-red);
    }

    .hw-label {
        font-size: 0.6875rem;
        color: var(--text-muted);
    }

    /* Admins */
    .admin-count-badge,
    .interface-count-badge {
        padding: 0.125rem 0.5rem;
        background: rgba(255, 255, 255, 0.1);
        border-radius: 6px;
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--text-secondary);
    }

    .admin-count-badge.warn {
        background: rgba(255, 204, 0, 0.15);
        color: var(--neon-yellow);
    }

    .admin-tags {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5rem;
    }

    .admin-tag {
        padding: 0.375rem 0.75rem;
        background: rgba(255, 45, 146, 0.1);
        border: 1px solid rgba(255, 45, 146, 0.2);
        border-radius: 6px;
        font-size: 0.75rem;
        color: var(--neon-pink);
    }

    .admin-tag.more {
        background: rgba(255, 255, 255, 0.05);
        border-color: var(--border-subtle);
        color: var(--text-muted);
    }

    /* Interfaces */
    .interfaces-grid {
        display: flex;
        flex-wrap: wrap;
        gap: 0.5rem;
    }

    .interface-chip {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        padding: 0.375rem 0.75rem;
        background: rgba(255, 255, 255, 0.05);
        border: 1px solid var(--border-subtle);
        border-radius: 6px;
        font-size: 0.75rem;
    }

    .iface-dot {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--neon-red);
    }

    .interface-chip.up .iface-dot {
        background: var(--neon-green);
        box-shadow: 0 0 6px var(--neon-green);
    }

    .iface-name {
        color: var(--text-primary);
        font-weight: 500;
    }

    .iface-zone {
        padding: 0.125rem 0.375rem;
        background: rgba(0, 240, 255, 0.1);
        border-radius: 4px;
        font-size: 0.5625rem;
        color: var(--neon-cyan);
        text-transform: uppercase;
    }

    .interface-chip.more {
        color: var(--text-muted);
        font-style: italic;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Enhanced Findings Section
       ═══════════════════════════════════════════════════════════════════════════ */
    .findings-panel {
        position: relative;
        border-radius: 16px;
        overflow: hidden;
    }

    .findings-panel-bg {
        position: absolute;
        inset: 0;
        background: var(--bg-card);
    }

    .findings-panel-border {
        position: absolute;
        inset: 0;
        border: 1px solid var(--border-subtle);
        border-radius: 16px;
    }

    .findings-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        flex-wrap: wrap;
        gap: 1rem;
        padding: 1.25rem 1.5rem;
        border-bottom: 1px solid var(--border-subtle);
    }

    .findings-title {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .findings-icon {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 40px;
        height: 40px;
        background: rgba(0, 240, 255, 0.1);
        border: 1px solid rgba(0, 240, 255, 0.2);
        border-radius: 10px;
        color: var(--neon-cyan);
    }

    .findings-title h3 {
        font-size: 1.125rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .severity-badges {
        display: flex;
        gap: 0.5rem;
        margin-left: auto;
    }

    .sev-badge {
        display: flex;
        align-items: center;
        gap: 0.375rem;
        padding: 0.375rem 0.75rem;
        background: rgba(255, 255, 255, 0.05);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        font-size: 0.75rem;
        font-weight: 600;
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .sev-badge.critical { color: var(--neon-red); }
    .sev-badge.high { color: var(--neon-orange); }
    .sev-badge.medium { color: var(--neon-yellow); }
    .sev-badge.low { color: var(--neon-cyan); }
    .sev-badge.info { color: var(--neon-purple); }

    .sev-badge.active {
        border-color: currentColor;
        background: currentColor;
    }

    .sev-badge.active span,
    .sev-badge.active :global(svg) {
        color: var(--bg-dark);
    }

    .sev-badge:hover:not(.active) {
        border-color: currentColor;
        background: rgba(255, 255, 255, 0.1);
    }

    .findings-search {
        flex: 1;
        min-width: 200px;
    }

    /* Findings Table */
    .findings-table-container {
        position: relative;
        z-index: 1;
        max-height: 500px;
        overflow-y: auto;
    }

    .findings-table {
        width: 100%;
        border-collapse: collapse;
    }

    .findings-table thead {
        position: sticky;
        top: 0;
        z-index: 2;
    }

    .findings-table th {
        padding: 0.875rem 1rem;
        background: rgba(0, 0, 0, 0.3);
        border-bottom: 1px solid var(--border-subtle);
        text-align: left;
        font-size: 0.6875rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .findings-table td {
        padding: 0.875rem 1rem;
        border-bottom: 1px solid var(--border-subtle);
        font-size: 0.875rem;
    }

    .finding-row {
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .finding-row:hover {
        background: rgba(0, 240, 255, 0.05);
    }

    .finding-row.selected {
        background: rgba(0, 240, 255, 0.1);
    }

    .col-severity {
        width: 80px;
    }

    .col-category {
        width: 160px;
        color: var(--text-muted);
    }

    .severity-dot-cell {
        display: inline-block;
        width: 10px;
        height: 10px;
        border-radius: 50%;
    }

    .severity-dot-cell.critical { background: var(--neon-red); box-shadow: 0 0 8px var(--neon-red); }
    .severity-dot-cell.high { background: var(--neon-orange); box-shadow: 0 0 8px var(--neon-orange); }
    .severity-dot-cell.medium { background: var(--neon-yellow); box-shadow: 0 0 8px var(--neon-yellow); }
    .severity-dot-cell.low { background: var(--neon-cyan); box-shadow: 0 0 8px var(--neon-cyan); }
    .severity-dot-cell.info { background: var(--neon-purple); box-shadow: 0 0 8px var(--neon-purple); }

    .no-findings-cell {
        text-align: center;
        padding: 3rem !important;
        color: var(--text-muted);
    }

    .no-findings-cell :global(svg) {
        color: var(--neon-green);
        margin-bottom: 0.5rem;
    }

    /* Finding Detail Panel */
    .finding-detail-panel {
        position: relative;
        z-index: 1;
        margin: 1rem 1.5rem 1.5rem;
        border-radius: 12px;
        overflow: hidden;
    }

    .detail-panel-bg {
        position: absolute;
        inset: 0;
        background: rgba(0, 240, 255, 0.05);
        border: 1px solid rgba(0, 240, 255, 0.2);
        border-radius: 12px;
    }

    .detail-header {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: flex-start;
        justify-content: space-between;
        padding: 1.25rem;
        border-bottom: 1px solid var(--border-subtle);
    }

    .detail-title-row {
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .severity-badge-large {
        padding: 0.375rem 0.75rem;
        border-radius: 6px;
        font-size: 0.625rem;
        font-weight: 700;
        text-transform: uppercase;
        letter-spacing: 0.05em;
    }

    .severity-badge-large.critical { background: rgba(255, 0, 64, 0.2); color: var(--neon-red); }
    .severity-badge-large.high { background: rgba(255, 149, 0, 0.2); color: var(--neon-orange); }
    .severity-badge-large.medium { background: rgba(255, 204, 0, 0.2); color: var(--neon-yellow); }
    .severity-badge-large.low { background: rgba(0, 240, 255, 0.2); color: var(--neon-cyan); }
    .severity-badge-large.info { background: rgba(191, 90, 242, 0.2); color: var(--neon-purple); }

    .detail-header h4 {
        font-size: 1rem;
        font-weight: 600;
        margin: 0;
        color: var(--text-primary);
    }

    .close-detail-btn {
        display: flex;
        align-items: center;
        justify-content: center;
        width: 32px;
        height: 32px;
        background: rgba(255, 255, 255, 0.05);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        color: var(--text-secondary);
        cursor: pointer;
        transition: all 0.2s ease;
    }

    .close-detail-btn:hover {
        background: rgba(255, 255, 255, 0.1);
        color: var(--text-primary);
    }

    .detail-body {
        position: relative;
        z-index: 1;
        padding: 1.25rem;
    }

    .detail-section {
        margin-bottom: 1.25rem;
    }

    .detail-section:last-child {
        margin-bottom: 0;
    }

    .detail-label {
        display: block;
        font-size: 0.625rem;
        font-weight: 600;
        color: var(--text-muted);
        text-transform: uppercase;
        letter-spacing: 0.05em;
        margin-bottom: 0.375rem;
    }

    .detail-body p {
        font-size: 0.875rem;
        color: var(--text-secondary);
        margin: 0;
        line-height: 1.6;
    }

    .detail-code {
        display: block;
        padding: 0.75rem 1rem;
        background: rgba(0, 0, 0, 0.3);
        border: 1px solid var(--border-subtle);
        border-radius: 8px;
        font-family: 'JetBrains Mono', monospace;
        font-size: 0.75rem;
        color: var(--neon-cyan);
        overflow-x: auto;
        white-space: pre-wrap;
    }

    .detail-section.recommendation {
        padding: 1rem;
        background: rgba(0, 255, 136, 0.05);
        border: 1px solid rgba(0, 255, 136, 0.2);
        border-radius: 8px;
    }

    .detail-section.recommendation .detail-label {
        color: var(--neon-green);
    }

    /* Pagination Enhancements */
    .pagination {
        position: relative;
        z-index: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 0.75rem;
        padding: 1.25rem 1.5rem;
        border-top: 1px solid var(--border-subtle);
    }

    .page-count {
        font-size: 0.75rem;
        color: var(--text-muted);
        margin-left: 0.5rem;
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Scrollbar
       ═══════════════════════════════════════════════════════════════════════════ */
    ::-webkit-scrollbar {
        width: 8px;
        height: 8px;
    }

    ::-webkit-scrollbar-track {
        background: rgba(0, 0, 0, 0.2);
        border-radius: 4px;
    }

    ::-webkit-scrollbar-thumb {
        background: linear-gradient(180deg, var(--neon-cyan), var(--neon-purple));
        border-radius: 4px;
    }

    ::-webkit-scrollbar-thumb:hover {
        background: linear-gradient(180deg, var(--neon-cyan), var(--neon-pink));
    }

    /* ═══════════════════════════════════════════════════════════════════════════
       Responsive
       ═══════════════════════════════════════════════════════════════════════════ */
    @media (max-width: 768px) {
        .header-content {
            flex-direction: column;
            gap: 1rem;
            text-align: center;
        }

        .title-section {
            flex-direction: column;
        }

        .nav-content {
            padding: 0.5rem 1rem;
            overflow-x: auto;
        }

        .nav-tab {
            padding: 0.625rem 1rem;
        }

        .tab-label {
            display: none;
        }

        .main-content {
            padding: 1rem;
        }

        .score-dashboard {
            grid-template-columns: 1fr;
        }

        .dimension-scores {
            grid-template-columns: 1fr;
        }

        .compare-selectors {
            flex-direction: column;
            align-items: stretch;
        }

        .compare-arrow {
            transform: rotate(90deg);
            padding: 0.5rem 0;
        }
    }

    /* Analysis Sub-Tabs */
    .analysis-subtabs {
        display: flex;
        gap: 0.5rem;
        margin-bottom: 1.5rem;
        padding: 0.25rem;
        background: rgba(0, 0, 0, 0.3);
        border-radius: 12px;
        border: 1px solid rgba(255, 255, 255, 0.05);
    }

    .subtab-btn {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.75rem 1.25rem;
        background: transparent;
        border: none;
        color: var(--text-secondary);
        font-size: 0.875rem;
        font-weight: 500;
        border-radius: 10px;
        cursor: pointer;
        transition: all 0.3s ease;
    }

    .subtab-btn:hover {
        color: var(--text-primary);
        background: rgba(255, 255, 255, 0.05);
    }

    .subtab-btn.active {
        color: var(--neon-cyan);
        background: rgba(0, 255, 255, 0.1);
        border: 1px solid rgba(0, 255, 255, 0.3);
    }

    /* Traffic Logs & ACC Sections */
    .traffic-logs-section,
    .acc-logs-section,
    .acc-section {
        background: var(--card-bg);
        border-radius: 16px;
        border: 1px solid var(--border-color);
        padding: 1.5rem;
        margin-bottom: 1.5rem;
    }

    .logs-header {
        display: flex;
        align-items: center;
        gap: 1rem;
        margin-bottom: 1.5rem;
        padding-bottom: 1rem;
        border-bottom: 1px solid var(--border-color);
    }

    .logs-icon {
        position: relative;
        width: 56px;
        height: 56px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(139, 92, 246, 0.2));
        border-radius: 14px;
        color: var(--neon-cyan);
    }

    .logs-icon-ring {
        position: absolute;
        inset: -3px;
        border: 2px solid rgba(0, 255, 255, 0.3);
        border-radius: 16px;
        animation: pulse-ring 2s ease-in-out infinite;
    }

    .logs-info h2 {
        font-size: 1.25rem;
        font-weight: 600;
        color: var(--text-primary);
        margin-bottom: 0.25rem;
    }

    .logs-info p {
        font-size: 0.875rem;
        color: var(--text-secondary);
    }

    .logs-content {
        min-height: 300px;
    }

    .logs-stats-grid {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
        gap: 1rem;
        margin-bottom: 1.5rem;
    }

    .log-stat-card {
        display: flex;
        align-items: center;
        gap: 0.75rem;
        padding: 1rem;
        background: rgba(0, 0, 0, 0.3);
        border-radius: 12px;
        border: 1px solid var(--border-color);
    }

    .log-stat-card .stat-icon {
        width: 40px;
        height: 40px;
        display: flex;
        align-items: center;
        justify-content: center;
        background: rgba(0, 255, 255, 0.1);
        border-radius: 10px;
        color: var(--neon-cyan);
    }

    .log-stat-card .stat-icon.allowed {
        background: rgba(16, 185, 129, 0.1);
        color: var(--neon-green);
    }

    .log-stat-card .stat-icon.denied {
        background: rgba(239, 68, 68, 0.1);
        color: var(--neon-red);
    }

    .log-stat-card .stat-info {
        display: flex;
        flex-direction: column;
    }

    .log-stat-card .stat-value {
        font-size: 1.25rem;
        font-weight: 700;
        color: var(--text-primary);
    }

    .log-stat-card .stat-label {
        font-size: 0.75rem;
        color: var(--text-secondary);
    }

    .logs-table-container {
        overflow-x: auto;
        border-radius: 12px;
        border: 1px solid var(--border-color);
    }

    .logs-table {
        width: 100%;
        border-collapse: collapse;
        font-size: 0.8125rem;
    }

    .logs-table th {
        padding: 0.75rem 1rem;
        text-align: left;
        font-weight: 600;
        color: var(--text-secondary);
        background: rgba(0, 0, 0, 0.4);
        border-bottom: 1px solid var(--border-color);
    }

    .logs-table td {
        padding: 0.625rem 1rem;
        color: var(--text-primary);
        border-bottom: 1px solid rgba(255, 255, 255, 0.03);
    }

    .logs-table .log-row:hover {
        background: rgba(255, 255, 255, 0.02);
    }

    .logs-table .log-row.denied {
        background: rgba(239, 68, 68, 0.05);
    }

    .logs-table .timestamp {
        font-family: 'JetBrains Mono', monospace;
        font-size: 0.75rem;
        color: var(--text-secondary);
    }

    .logs-table .source,
    .logs-table .dest {
        font-family: 'JetBrains Mono', monospace;
    }

    .logs-table .action {
        font-weight: 600;
        text-transform: uppercase;
        font-size: 0.6875rem;
    }

    .logs-table .action.allow {
        color: var(--neon-green);
    }

    .logs-table .action.deny {
        color: var(--neon-red);
    }

    .no-logs-message {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        padding: 3rem;
        text-align: center;
        color: var(--text-secondary);
    }

    .no-logs-message h3 {
        margin: 1rem 0 0.5rem;
        color: var(--text-primary);
    }

    .no-logs-message p {
        max-width: 400px;
    }

    /* ACC Grid */
    .acc-grid {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
        gap: 1.5rem;
    }

    .acc-card {
        background: rgba(0, 0, 0, 0.3);
        border-radius: 12px;
        border: 1px solid var(--border-color);
        padding: 1.25rem;
    }

    .acc-card-title {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.9375rem;
        font-weight: 600;
        color: var(--text-primary);
        margin-bottom: 1rem;
        padding-bottom: 0.75rem;
        border-bottom: 1px solid var(--border-color);
    }

    .acc-list {
        display: flex;
        flex-direction: column;
        gap: 0.75rem;
    }

    .acc-item {
        position: relative;
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 0.5rem 0;
    }

    .acc-item-name {
        font-size: 0.8125rem;
        color: var(--text-primary);
        z-index: 1;
    }

    .acc-item-value {
        font-size: 0.75rem;
        color: var(--text-secondary);
        font-family: 'JetBrains Mono', monospace;
        z-index: 1;
    }

    .acc-bar {
        position: absolute;
        left: 0;
        top: 0;
        bottom: 0;
        background: linear-gradient(90deg, rgba(0, 255, 255, 0.15), rgba(0, 255, 255, 0.05));
        border-radius: 4px;
        transition: width 0.5s ease;
    }

    .acc-bar.user-bar {
        background: linear-gradient(90deg, rgba(139, 92, 246, 0.15), rgba(139, 92, 246, 0.05));
    }

    .acc-bar.dest-bar {
        background: linear-gradient(90deg, rgba(16, 185, 129, 0.15), rgba(16, 185, 129, 0.05));
    }
</style>