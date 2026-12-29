#!/usr/bin/env nu
# Description: Mechanical pass across showcase/src/pages/*.rs + showcase_tabs.rs for missing classes, arbitrary shadows/hexes, non-swatch purple leaks, and high-frequency Italian boilerplate.
# Usage: nu scripts/AI/8-fix-showcase-mechanical.nu [--dry-run]
# Reused modules: scripts/AI/1-lib.nu (via CLI dispatch, see `lib`/`lib-run` below)

# Helpers live in scripts/AI/1-lib.nu and are reached through its CLI dispatch:
# nushell `source` only accepts parse-time constant paths, so `source 1-lib.nu`
# breaks whenever this script runs from a different CWD (`nu scripts/AI/<script>.nu`
# from the workspace root, as documented). `lib` returns the helper's stdout as a
# string and raises on failure; `lib-run` streams apply-replacements progress live
# and raises on failure (files/rules travel as JSON argv).
def lib [...args: string] {
    let out = (nu ($env.FILE_PWD | path join "1-lib.nu") ...$args | complete)
    if $out.exit_code != 0 {
        error make { msg: $"1-lib.nu ($args | str join ' ') failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
    $out.stdout | str trim
}

def lib-run [
    command: string
    files: string
    rules: string
    --dry-run
    --label: string = "Replacements"
] {
    let dry_flag = if $dry_run { ["--dry-run"] } else { [] }
    # Captured via `complete` so the exit code is checked reliably; progress
    # output is printed after the subprocess finishes.
    let out = (nu ($env.FILE_PWD | path join "1-lib.nu") $command $files $rules ...$dry_flag "--label" $label | complete)
    if ($out.stdout | str trim | is-not-empty) {
        print ($out.stdout | str trim)
    }
    if $out.exit_code != 0 {
        error make { msg: $"1-lib.nu ($command) failed \(exit $($out.exit_code)\): ($out.stderr | str trim)" }
    }
}

def class-and-hex-rules [] {
    [
        # Missing RSX classes & invalid arbitrary tokens (verified against crate/scss/)
        ["sd-surface-1", "sd-surface", "literal"],
        ["\"sd-motion-demo cursor-pointer\"", "\"cursor-pointer\"", "literal"],
        ["\"app-shell\"", "\"sd-app-shell\"", "literal"],
        ["\"content-container\"", "\"sd-content\"", "literal"],
        ["scale-[1.01]", "scale-105", "literal"],

        # Arbitrary shadow-[...] tokens
        ["shadow-[0_0_24px_rgba(168,85,247,0.25)]", "specular-top-accent", "literal"],
        ["shadow-[0_0_16px_rgba(168,85,247,0.3)]", "shadow-md", "literal"],
        ["shadow-[0_0_15px_rgba(168,85,247,0.15)]", "shadow-md", "literal"],
        ["shadow-[0_0_14px_rgba(16,185,129,0.2)]", "shadow-md", "literal"],
        ["shadow-[0_0_12px_rgba(168,85,247,0.25)]", "shadow-sm", "literal"],
        ["shadow-[0_0_10px_rgba(168,85,247,0.3)]", "shadow-sm", "literal"],
        ["shadow-[0_0_10px_rgba(16,185,129,0.3)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(168,85,247,0.8)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(168,85,247,0.6)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(168,85,247,0.5)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(52,211,153,0.6)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(52,211,153,0.5)]", "shadow-sm", "literal"],
        ["shadow-[0_0_8px_rgba(34,211,238,0.6)]", "shadow-sm", "literal"],

        # Hardcoded dark hex utility classes (replaced with theme-aware surfaces)
        ["bg-[#0c0c12]/80", "sd-panel", "literal"],
        ["bg-[#0c0c12]", "sd-panel", "literal"],
        ["bg-[#0e0e14]", "sd-panel", "literal"],
        ["bg-[#060608]", "sd-surface", "literal"],
        ["bg-[#09090d]", "sd-surface", "literal"],
        ["bg-[#07070b]", "sd-surface", "literal"],
        ["bg-[#030305]", "sd-content", "literal"],
        ["box-shadow: 0 0 6px #a855f7;", "box-shadow: 0 0 6px var(--sd-accent);", "literal"],
    ]
}

def purple-leak-rules [] {
    [
        # Solid purple buttons/dots -> custom accent background
        ["bg-purple-600 text-white", "sd-btn--primary-custom", "literal"],
        ["bg-purple-600/30", "bg-white/[0.08]", "literal"],
        ["bg-purple-600", "sd-btn--primary-custom", "literal"],
        ["bg-purple-500/10", "bg-white/[0.06]", "literal"],
        ["bg-purple-500", "sd-btn--primary-custom", "literal"],
        ["bg-purple-400", "sd-btn--primary-custom", "literal"],

        # Soft/dark purple backgrounds -> theme-adaptive surface tints
        ["bg-purple-950/80", "bg-white/[0.08]", "literal"],
        ["bg-purple-950/60", "bg-white/[0.08]", "literal"],
        ["bg-purple-950/40", "bg-white/[0.04]", "literal"],
        ["bg-purple-950/30", "bg-white/[0.04]", "literal"],
        ["bg-purple-950/20", "bg-white/[0.03]", "literal"],
        ["bg-purple-950", "bg-white/[0.08]", "literal"],
        ["bg-purple-900/60", "bg-white/[0.08]", "literal"],
        ["bg-purple-900/20", "bg-white/[0.04]", "literal"],
        ["hover:bg-purple-900", "hover:bg-white/[0.08]", "literal"],

        # Text purple -> semantic accent text
        ["text-purple-400/80", "sd-text-accent", "literal"],
        ["text-purple-400", "sd-text-accent", "literal"],
        ["text-purple-300", "sd-text-accent-bright", "literal"],
        ["text-purple-200", "sd-text-accent-bright", "literal"],
        ["hover:text-purple-300", "hover:text-white", "literal"],
        [" group-hover:text-purple-300", "", "literal"],

        # Border / focus / decoration purple -> semantic accent border / clean focus
        [" hover:border-purple-500/40", "", "literal"],
        [" hover:border-purple-500/30", "", "literal"],
        [" focus:border-purple-500", "", "literal"],
        [" focus:ring-purple-400", "", "literal"],
        [" decoration-purple-500/50", "", "literal"],
        [" accent-purple-500", "", "literal"],
        ["border-purple-500/80", "sd-border-accent", "literal"],
        ["border-purple-500/50", "sd-border-accent", "literal"],
        ["border-purple-500/40", "sd-border-accent", "literal"],
        ["border-purple-500/30", "sd-border-accent", "literal"],
        ["border-purple-500/20", "sd-border-accent", "literal"],
        ["border-purple-500", "sd-border-accent", "literal"],
        ["border-purple-600", "sd-border-accent", "literal"],
        ["border-purple-400/40", "sd-border-accent", "literal"],
        ["border-purple-800/50", "sd-border-accent", "literal"],
        ["border-purple-800/40", "sd-border-accent", "literal"],
        ["border-purple-800/30", "sd-border-accent", "literal"],
    ]
}

def italian-boilerplate-rules [] {
    [
        # Exact Italian comments across showcase/src/pages/*.rs
        ["// Oppure il componente dedicato BackToTop", "// Or the dedicated BackToTop component", "literal"],
        ["// Componente BackToTop attivo sullo scroll reale della pagina", "// Active BackToTop component on real page scroll", "literal"],
        ["// Barra di Navigazione Mobile Ancorata", "// Anchored Mobile Bottom Navigation Bar", "literal"],
        ["// iOS / Mobile Home Indicator Bar (visibile se safe_area è attiva)", "// iOS / Mobile Home Indicator Bar (visible when safe_area is enabled)", "literal"],
        ["// Pannello Specifiche Tecniche", "// Technical Specifications Panel", "literal"],
        ["// 2. Carosello Immagini Full-Bleed (senza bordi)", "// 2. Full-Bleed Image Carousel (borderless)", "literal"],
        ["// 1. Carosello Contenuto & Schede con Padding Protetto", "// 1. Content & Card Carousel with Protected Padding", "literal"],
        ["// 2. Carosello Immagini Full-Bleed (Senza Spazio con i Bordi)", "// 2. Full-Bleed Image Carousel (Edge-to-Edge)", "literal"],
        ["// Dati di esempio per grafici cartesiani (Area, Bar, Line)", "// Sample data for Cartesian charts (Area, Bar, Line)", "literal"],
        ["// Apertura verso l'alto (quando vicino al fondo della card)", "// Open upward (when near bottom of card)", "literal"],
        ["// Nel pulsante submit", "// Inside the submit button", "literal"],
        ["// Telemetria di stato del form", "// Form state telemetry", "literal"],
        ["// Includi il foglio di stile SCSS nativo", "// Include the native SCSS stylesheet", "literal"],
        ["// Stile selezionato / non selezionato...", "// Selected / unselected style...", "literal"],
        ["// Barra dei menu principale al di sotto della barra del titolo e sopra la barra di ricerca comandi", "// Main menubar below the title bar and above the command search bar", "literal"],
        ["// Menu Sicurezza", "// Security Menu", "literal"],
        ["// Barra di ricerca comandi posizionata subito al di sotto", "// Command search bar positioned immediately below", "literal"],
        ["// Preview box: Mockup Barra laterale completa Shadow UI affiancato al pannello info", "// Preview box: Full Shadow UI sidebar mockup beside the info panel", "literal"],
        ["// Dati fittizi per la demo interattiva basata sulla pagina attiva", "// Mock data for the interactive demo based on the active page", "literal"],
        ["// Icona Personalizzata (Flame)", "// Custom Icon (Flame)", "literal"],
        ["// Ricerca debounced", "// Debounced search", "literal"],
        ["// Appunti", "// Notes", "literal"],
        ["// 1. Select singolo con ricerca e clearable", "// 1. Single select with search and clearable", "literal"],
        ["// Telemetria Stato Reattivo", "// Reactive State Telemetry", "literal"],
        ["// Reference API Specifica Divisa per Componente (SC-10)", "// Component-Split API Reference (SC-10)", "literal"],
        ["// Step 0: Identità", "// Step 0: Identity", "literal"],
        ["// Stato finale completato", "// Completed final state", "literal"],
        ["/// Genera il tema custom con tutte le personalizzazioni e override componenti.", "/// Generates the custom theme with all customizations and component overrides.", "literal"],
        ["// Barra di Stato Persistenza & Preset di Partenza Rapidi", "// Persistence Status Bar & Quick Starter Presets", "literal"],
        ["// Sezione Editor a Schede (Configurazione Tema)", "// Tabbed Editor Section (Theme Configuration)", "literal"],
        ["// Selettore Schede Editor", "// Editor Tab Selector", "literal"],
        ["// Contenuto Schede", "// Tab Content", "literal"],
        ["// Colonna Sinistra: Nome e Colore Primario", "// Left Column: Name and Primary Color", "literal"],
        ["// Personalizzazione Colore Custom HEX", "// Custom HEX Color Customization", "literal"],
        ["// Stile di Elevazione", "// Elevation Style", "literal"],
        ["// 2. Schede & Metriche", "// 2. Cards & Metrics", "literal"],
        ["// Testo con varianti di dimensione:", "// Text with size variants:", "literal"],
        ["// Placeholder Card profilo durante caricamento:", "// Profile card placeholder while loading:", "literal"],

        # High-frequency repeated Italian UI labels & strings (exact quoted strings)
        ["\"Sicurezza\"", "\"Security\"", "literal"],
        ["\"Sicurezza & Accesso\"", "\"Security & Access\"", "literal"],
        ["\"Navigazione\"", "\"Navigation\"", "literal"],
        ["\"Navigazione Rapida\"", "\"Quick Navigation\"", "literal"],
        ["\"Dimensione:\"", "\"Size:\"", "literal"],
        ["\"Dimensione Avatar:\"", "\"Avatar Size:\"", "literal"],
        ["\"Stato di Presenza:\"", "\"Presence Status:\"", "literal"],
        ["\"Opzione\"", "\"Option\"", "literal"],
        ["\"Stato Reattivo Signal:\"", "\"Reactive Signal State:\"", "literal"],
        ["\"Nessuna azione selezionata\"", "\"No action selected\"", "literal"],
        ["\"Nessuna azione eseguita\"", "\"No action executed\"", "literal"],
        ["\"Impossibile copiare negli appunti.\"", "\"Unable to copy to clipboard.\"", "literal"],
        ["\"Identità\"", "\"Identity\"", "literal"],
        ["\"Stato Errore\"", "\"Error State\"", "literal"],
        ["\"Stato di Errore\"", "\"Error State\"", "literal"],
        ["\"Stato Disabilitato\"", "\"Disabled State\"", "literal"],
        ["\"Stato Attivo\"", "\"Active State\"", "literal"],
        ["\"Stato\"", "\"Status\"", "literal"],
        ["\"Nuovo File\"", "\"New File\"", "literal"],
        ["\"Pannello Operativo\"", "\"Operations Panel\"", "literal"],
        ["\"Pannello Sinistro\"", "\"Left Panel\"", "literal"],
        ["\"Pannello Destro\"", "\"Right Panel\"", "literal"],
        ["\"Vai alla Home\"", "\"Go to Home\"", "literal"],
        ["\"Affidabilità\"", "\"Reliability\"", "literal"],
        ["\"Testo Etichetta:\"", "\"Label Text:\"", "literal"],
        ["\"Cerca\"", "\"Search\"", "literal"],
        ["\"Colore:\"", "\"Color:\"", "literal"],
        ["\"VALORE:\"", "\"VALUE:\"", "literal"],
        ["\"Componenti\"", "\"Components\"", "literal"],
        ["\"Aggiungi membro\"", "\"Add member\"", "literal"],
        ["\"Nessun file presente.\"", "\"No files present.\"", "literal"],
        ["\"Copia comando negli appunti\"", "\"Copy command to clipboard\"", "literal"],
        ["\"Esempio Card Caricamento:\"", "\"Loading Card Example:\"", "literal"],
        ["\"Modalità Display\"", "\"Display Mode\"", "literal"],
        ["\"Testo prima dell'elemento\"", "\"Text before element\"", "literal"],
        ["\"Testo dopo l'elemento\"", "\"Text after element\"", "literal"],
        ["\"Stato di Recapito (DeliveryStatus):\"", "\"Delivery Status (DeliveryStatus):\"", "literal"],
        ["\"Testo del Messaggio:\"", "\"Message Text:\"", "literal"],
        ["\"Simula l'attivazione della tastiera\"", "\"Simulate keyboard activation\"", "literal"],
        ["\"Aspect Ratio 16:9 garantito senza CLS\"", "\"Guaranteed 16:9 Aspect Ratio with zero CLS\"", "literal"],
        ["\"Chiavi pubbliche e token di sicurezza.\"", "\"Public keys and security tokens.\"", "literal"],
        ["\"Connettività decentralizzata P2P\"", "\"Decentralized P2P connectivity\"", "literal"],
        ["\"Fai clic sulle frecce chevron per espandere/collassare i rami dell'albero mesh e sui nodi per selezionarli.\"", "\"Click the chevron arrows to expand/collapse mesh tree branches and click nodes to select them.\"", "literal"],
        ["\"Questo modulo include parametri e pulsanti la cui interazione viene inibita mentre l'overlay è visibile.\"", "\"This module includes parameters and buttons whose interaction is blocked while the overlay is visible.\"", "literal"],

        # Clean out small 1-5 line page files' exact PropRow / Text strings
        ["\"Elementi o componenti racchiusi all'interno della transizione.\"", "\"Elements or components wrapped inside the transition.\"", "literal"],
        ["\"Dimensione dell'avatar (Xs: 24px, Sm: 32px, Md: 40px, Lg: 48px, Xl: 64px)\"", "\"Avatar size (Xs: 24px, Sm: 32px, Md: 40px, Lg: 48px, Xl: 64px)\"", "literal"],
        ["\"Rappresentazione del profilo, rubrica e nodi mesh con fallback ad iniziali su gradiente matematico e stato di connettività real-time.\"", "\"Profile, directory, and mesh node representation with deterministic gradient initials fallback and real-time connectivity status.\"", "literal"],
        ["\"Se impostato a true, utilizza display: inline-flex anziché display: flex.\"", "\"When true, uses display: inline-flex instead of display: flex.\"", "literal"],
        ["\"Contenitore utility per centrare istantaneamente il contenuto sia in orizzontale che in verticale senza codice CSS boilerplate, con supporto per layout a blocco o inline.\"", "\"Utility container to instantly center content horizontally and vertically without CSS boilerplate, supporting block or inline layouts.\"", "literal"],
        ["\"Micro-icona di recapito: Sending (orologio), Sent (spunta), Delivered (doppia spunta), Failed\"", "\"Delivery micro-icon: Sending (clock), Sent (check), Delivered (double check), Failed\"", "literal"],
        ["\"Badge opzionale di crittografia (es. Post-Quantum PQ o icona lucchetto)\"", "\"Optional encryption badge (e.g. Post-Quantum PQ or lock icon)\"", "literal"],
        ["\"Sorgente di testo da visualizzare con formattazione e syntax highlighting\"", "\"Source text to display with formatting and syntax highlighting\"", "literal"],
        ["\"Nome file visualizzato nel badge della barra superiore (es. \\\"main.rs\\\")\"", "\"File name displayed in the top bar badge (e.g. \\\"main.rs\\\")\"", "literal"],
        ["\"Abilita la colonna con la numerazione progressiva delle righe\"", "\"Enables the sequential line numbers column\"", "literal"],
        ["\"Mostra il pulsante di copia negli appunti con feedback di avvenuta copia\"", "\"Shows the copy-to-clipboard button with copy confirmation feedback\"", "literal"],
        ["\"Visualizzatore di codice sorgente con syntax highlighting multilinguaggio, numerazione righe, badge di file e pulsante rapido di copia.\"", "\"Source code viewer with multi-language syntax highlighting, line numbers, file badge, and quick copy button.\"", "literal"],
        ["\"Dati dell'autore (nome, avatar, stato presenza, ruolo)\"", "\"Author metadata (name, avatar, presence status, role)\"", "literal"],
        ["\"Scheda ricca per la visualizzazione di documenti, allegati e file con thumbnail preview, badge cromatici di formato e barra azioni rapide in hover.\"", "\"Rich card for displaying documents, attachments, and files with thumbnail preview, format color badges, and hover quick actions.\"", "literal"],
        ["\"Handler richiamato al rilascio di file validi o selezione da finestra\"", "\"Handler invoked when valid files are dropped or selected from the file dialog\"", "literal"],
        ["\"Dimensione massima consentita in byte per ciascun file\"", "\"Maximum allowed file size in bytes per file\"", "literal"],
        ["\"Attiva lo stato di caricamento con spinner e blocco delle interazioni\"", "\"Activates loading state with spinner and blocks user interactions\"", "literal"],
        ["\"Area interattiva di caricamento file tramite Drag-and-Drop o selezione da file manager, con feedback visivo di hover e reject.\"", "\"Interactive file upload zone via Drag-and-Drop or file picker, with hover and reject visual feedback.\"", "literal"],
        ["\"Dimensione geometrica degli avatar (Xs, Sm, Md, Lg, Xl)\"", "\"Geometric size of the avatars (Xs, Sm, Md, Lg, Xl)\"", "literal"],
        ["\"Mostra pulsante circolare tratteggiato + per invitare collaboratori\"", "\"Shows a dashed circular + button to invite collaborators\"", "literal"],
        ["\"Cluster compatto di avatar di collaboratori in stile Microsoft Fluent UI con disposizione sovrapposta, badge di presenza e menu di overflow (+N altri).\"", "\"Compact Microsoft Fluent UI-style collaborator avatar cluster with overlapping layout, presence badges, and overflow menu (+N more).\"", "literal"],
        ["\"Testo opzionale visualizzato direttamente sotto la legenda\"", "\"Optional helper text displayed directly below the legend\"", "literal"],
        ["\"Stile grafico del contenitore (Default, Filled, Ungrouped)\"", "\"Visual container style (Default, Filled, Ungrouped)\"", "literal"],
        ["\"Se true, disabilita il contenitore e a cascata tutti i controlli nativi contenuti\"", "\"When true, disables the container and cascades to all contained native controls\"", "literal"],
        ["\"Raggruppa semanticamente controlli correlati all'interno di un modulo con legenda integrata e supporto allo stato disabled a cascata.\"", "\"Semantically groups related form controls with an integrated legend and cascading disabled state support.\"", "literal"],
        ["\"Allineamento verticale delle celle (Start, Center, End, Stretch, Baseline).\"", "\"Vertical cell alignment (Start, Center, End, Stretch, Baseline).\"", "literal"],
        ["\"Numero di colonne occupate nella griglia a 12 colonne (1..=12).\"", "\"Number of columns spanned in the 12-column grid (1..=12).\"", "literal"],
        ["\"Numero di colonne a larghezza equivalente della SimpleGrid (1..=12).\"", "\"Number of equal-width columns in SimpleGrid (1..=12).\"", "literal"],
        ["\"Se abilitato, forza tutti gli elementi figli ad espandersi equamente per riempire lo spazio residuo.\"", "\"When enabled, forces all child elements to expand equally to fill remaining space.\"", "literal"],
        ["\"Primitiva Flexbox orizzontale ad alta ergonomia. Gestisce allineamento, giustificazione, spaziatura tokenizzata uniforme e ritorno a capo automatico senza codice CSS boilerplate.\"", "\"High-ergonomics horizontal Flexbox primitive. Handles alignment, justification, uniform tokenized spacing, and wrapping without CSS boilerplate.\"", "literal"],
        ["\"Colore e alone luminoso (Violet, Emerald, Rose, Amber, Cyan)\"", "\"Color and glow aura (Violet, Emerald, Rose, Amber, Cyan)\"", "literal"],
        ["\"Dimensione del dot o badge (Sm, Md, Lg)\"", "\"Size of the dot or badge (Sm, Md, Lg)\"", "literal"],
        ["\"Punto di stato o badge contatore ancorato agli angoli di qualsiasi elemento (avatar, pulsanti, icone) con supporto per onda radar pulsante.\"", "\"Status dot or counter badge anchored to any element corner (avatars, buttons, icons) with pulsing radar wave support.\"", "literal"],
        ["\"Controllo esplicito della visibilità del keytip (None = sempre visibile se non disabled)\"", "\"Explicit keytip visibility control (None = always visible unless disabled)\"", "literal"],
        ["\"Elemento interattivo associato alla scorciatoia\"", "\"Interactive element associated with the shortcut\"", "literal"],
        ["\"Micro-etichette di scorciatoia da tastiera in sovrimpressione su comandi e pulsanti (stile Office Ribbon / IntelliJ).\"", "\"Keyboard shortcut micro-badges overlaid on commands and buttons (Office Ribbon / IntelliJ style).\"", "literal"],
        ["\"Dimensione dell'icona animata dello spinner in pixel\"", "\"Animated spinner icon size in pixels\"", "literal"],
        ["\"Testo opzionale visualizzato al di sotto dello spinner di caricamento\"", "\"Optional text displayed below the loading spinner\"", "literal"],
        ["\"Contenuto isolato o form da proteggere durante il caricamento\"", "\"Isolated content or form protected while loading\"", "literal"],
        ["\"Abilita il lightbox modale a schermo intero con zoom e navigazione\"", "\"Enables fullscreen modal lightbox with zoom and navigation\"", "literal"],
        ["\"Griglia a cascata in stile Pinterest con altezze eterogenee distribuite fluidamente e visualizzatore Lightbox modale integrato.\"", "\"Pinterest-style waterfall grid with smoothly distributed variable heights and built-in modal Lightbox viewer.\"", "literal"],
        ["\"Slot per la navigazione destra (link, pulsanti di azione, switcher tema)\"", "\"Right navigation slot (links, action buttons, theme switcher)\"", "literal"],
        ["\"Barra di navigazione superiore trasparente con sfocatura ottica (backdrop-blur-md), specular top highlight e contenitore responsive.\"", "\"Transparent top navigation bar with optical blur (backdrop-blur-md), specular top highlight, and responsive container.\"", "literal"],
        ["\"Spessore della barra: Sm (4px), Md (8px), Lg (12px)\"", "\"Bar thickness: Sm (4px), Md (8px), Lg (12px)\"", "literal"],
        ["\"Numero di righe di testo da simulare (l'ultima riga è resa leggermente più corta)\"", "\"Number of text lines to simulate (the last line is slightly shorter)\"", "literal"],
        ["\"Placeholder di caricamento asincrono con animazione shimmer wave per profili, messaggi e schede prima della ricezione dei dati.\"", "\"Async loading placeholder with shimmer wave animation for profiles, messages, and cards before data arrives.\"", "literal"],
        ["\"Spaziatura verticale uniforme tra tutti i figli dello Stack (None, Xs, Sm, Md, Lg, Xl).\"", "\"Uniform vertical spacing across all Stack children (None, Xs, Sm, Md, Lg, Xl).\"", "literal"],
        ["\"Primitiva Flexbox verticale a colonna per impilare componenti con spaziatura tokenizzata rigorosa, allineamento calibrato e zero margini esterni dispersivi.\"", "\"Vertical column Flexbox primitive for stacking components with strict tokenized spacing, calibrated alignment, and zero stray margins.\"", "literal"],
        ["\"Testo visualizzato all'interno del fumetto fluttuante del tooltip\"", "\"Text displayed inside the floating tooltip bubble\"", "literal"],
        ["\"Gerarchia ricorsiva dei nodi con id, label, sublabel, icona e figli\"", "\"Recursive node hierarchy with id, label, sublabel, icon, and children\"", "literal"],
        ["\"Struttura gerarchica per topologie di rete mesh, mappe dei nodi subordinati e filesystem con guide di connessione e indicatori di latenza.\"", "\"Hierarchical tree for mesh network topologies, subordinate node maps, and filesystems with connection guides and latency indicators.\"", "literal"],
        ["\"Altezza uniforme in pixel di ogni singola riga per il calcolo geometrico\"", "\"Uniform pixel height of each row for geometric calculation\"", "literal"],
    ]
}

def main [--dry-run] {
    let root = (lib workspace-root)
    let page_files = (lib showcase-rs-files | from json | where {|f| ($f | path dirname | path basename) == "pages" })
    let class_files = ($page_files | append ($root | path join "showcase" "src" "components" "showcase_tabs.rs"))
    let non_swatch_purple_files = ($page_files | where {|f|
        not (($f | path basename) in ["carousel.rs", "tables.rs", "scroll_area.rs"])
    })
    let scroll_area_file = ($page_files | where {|f| ($f | path basename) == "scroll_area.rs" })

    lib-run apply-replacements ($class_files | to json) ((class-and-hex-rules) | to json) --dry-run=$dry_run --label "Classes & dark hexes"
    lib-run apply-replacements ($non_swatch_purple_files | to json) ((purple-leak-rules) | to json) --dry-run=$dry_run --label "Non-swatch purple leaks"
    lib-run apply-replacements ($scroll_area_file | to json) '[["sd-text-accent/80", "sd-text-accent", "literal"], ["text-purple-400/80", "sd-text-accent", "literal"], ["text-purple-400", "sd-text-accent", "literal"]]' --dry-run=$dry_run --label "ScrollArea accent text"
    lib-run apply-replacements ($page_files | to json) ((italian-boilerplate-rules) | to json) --dry-run=$dry_run --label "Italian boilerplate"
}
