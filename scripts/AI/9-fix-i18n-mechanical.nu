#!/usr/bin/env nu
# Description: Mechanical i18n pass translating scoped crate/src/ comments and recurring showcase/src/pages/ Italian boilerplate to English.
# Usage: nu scripts/AI/9-fix-i18n-mechanical.nu [--dry-run]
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

# Every rule for crate/src/ MUST be anchored to `(?m)^([ \t]*//[/!]?[ \t]*)` and use `${1}` so non-comment Rust code and strings are never touched.
def crate-comment-rules [] {
    [
        # Generic doc-comment component / prop headers (most specific first)
        ['(?m)^([ \t]*///[ \t]*)Proprietà del componente di completamento (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the $2 completion component.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del componente contenitore (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the $2 container component.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del componente (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the $2 component.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà per il componente (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the $2 component.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà della singola voce o destinazione (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for a single item or destination in $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà della singola voce di menu (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for a single menu item in $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del singolo step (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for a single step in $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del pannello laterale destro (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the right side panel $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del pannello di navigazione sinistro (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the left navigation panel $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del piè di pagina (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the footer $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà dell''intestazione (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the header $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà dell''area di contenuto principale (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the main content area $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del layout contenitore master (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the master container layout $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà della barra dei menu (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the menubar $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del menu a discesa (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the dropdown menu $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del pannello a comparsa (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the popup panel $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del pulsante di attivazione (\[`[^`]+`\]|[^.\n]+)\.$', '${1}Props for the trigger button $2.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà del controllo singolo di paginazione\.$', '${1}Props for an individual pagination control.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Proprietà persona per collaboratori, autori di documenti, timeline e facepile\.$', '${1}Person props for collaborators, document authors, timelines, and facepiles.', "regex"],

        # High-frequency repeated doc-comment lines
        ['(?m)^([ \t]*///[ \t]*)Callback invocata ad ogni variazione del testo\.$', '${1}Callback invoked on every text change.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Callback invocata al click sulla destinazione\.$', '${1}Callback invoked when the destination is clicked.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Callback invocata al click sulla voce\.$', '${1}Callback invoked when the item is clicked.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Callback invocato alla selezione di un giorno\.$', '${1}Callback invoked when a day is selected.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Testo di aiuto o istruzione secondaria sotto al campo\.$', '${1}Helper text or secondary instruction below the field.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Testo segnaposto informativo visibile (?:a campo vuoto|quando il campo è vuoto)\.$', '${1}Informative placeholder text shown when the field is empty.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Testo visibile dell''elemento\.$', '${1}Visible label text for the item.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Etichetta testuale della voce\.$', '${1}Text label for the item.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Etichetta testuale principale dello step\.$', '${1}Primary text label for the step.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Etichetta testuale della destinazione visualizzata sotto l''icona\.$', '${1}Destination text label displayed below the icon.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se il controllo è disabilitato\. Defaults to false\.$', '${1}Whether the control is disabled. Defaults to false.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se includere il pulsante rapido di copia negli appunti\. Defaults to true\.$', '${1}Whether to include the quick copy-to-clipboard button. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se mostrare la numerazione delle righe sul margine sinistro\. Defaults to true\.$', '${1}Whether to show line numbers along the left margin. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se mostrare il pulsante per cancellare la selezione\. Defaults to true\.$', '${1}Whether to show the clear-selection button. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se mostrare l''icona centrale con indicatore di presa tattile\. Defaults to true\.$', '${1}Whether to show the center tactile grip handle icon. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se mostrare le frecce laterali di navigazione precedente/successiva\. Defaults to true\.$', '${1}Whether to show previous/next side navigation arrows. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se mostrare lo stato di caricamento in corso con spinner\. Defaults to false\.$', '${1}Whether to show the loading state with a spinner. Defaults to false.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se disabilitare il ridimensionamento della maniglia\. Defaults to false\.$', '${1}Whether to disable handle resizing. Defaults to false.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se chiudere automaticamente il palette alla selezione di un''azione\. Defaults to true\.$', '${1}Whether to close the palette automatically when an action is selected. Defaults to true.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se consentire il caricamento di più file contemporaneamente\. Defaults to false\.$', '${1}Whether to allow uploading multiple files simultaneously. Defaults to false.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Se true, l''intera sezione può essere aperta/collassata\.$', '${1}If true, the entire section can be expanded or collapsed.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)URL di navigazione \(renderizza un tag `<a>`\)\.$', '${1}Navigation URL (renders an `<a>` tag).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)URL di navigazione opzionale\.$', '${1}Optional navigation URL.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Stato di collasso controllato localmente \(sovrascrive il context di AppShell se specificato\)\.$', '${1}Locally controlled collapse state (overrides the AppShell context when specified).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Stato di apertura controllato esternamente\.$', '${1}Externally controlled open state.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Stato di apertura controllato esternamente per i sottomenu\.$', '${1}Externally controlled open state for submenus.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Stato di apertura iniziale se non controllato \(default: true\)\.$', '${1}Initial open state when uncontrolled (default: true).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Stato iniziale di apertura per i sottomenu figli \(default: false\)\.$', '${1}Initial open state for child submenus (default: false).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Indica se questa destinazione è attualmente attiva\.$', '${1}Indicates whether this destination is currently active.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Indica se questo link rappresenta la pagina o destinazione attualmente attiva\.$', '${1}Indicates whether this link represents the currently active page or destination.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Indica se questo è l''elemento corrente attivo della pagina \(applica `aria-current="page"`\)\.$', '${1}Indicates whether this is the current active page item (applies `aria-current="page"`).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona grafica associata\.$', '${1}Associated icon.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona vettoriale di contesto\.$', '${1}Contextual vector icon.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona vettoriale a sinistra\.$', '${1}Left-side vector icon.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona vettoriale di contesto posizionata a sinistra\.$', '${1}Contextual vector icon positioned on the left.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona opzionale posizionata prima del testo\.$', '${1}Optional icon positioned before the text.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Icona opzionale visualizzata a sinistra dell''etichetta\.$', '${1}Optional icon displayed to the left of the label.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Contenuto interno del pannello\.$', '${1}Inner content of the panel.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Contenuto interno della slide\.$', '${1}Inner content of the slide.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Classi CSS aggiuntive per il contenitore della modale\.$', '${1}Additional CSS classes for the modal container.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Classi CSS addizionali per il contenitore di navigazione `<nav>`\.$', '${1}Additional CSS classes for the `<nav>` navigation container.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione dei controlli tattili \(default: `ControlSize::Md`\)\.$', '${1}Tactile control size (default: `ControlSize::Md`).', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione del SegmentedControl\.$', '${1}Size of the SegmentedControl.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione in byte del file\.$', '${1}File size in bytes.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione percentuale iniziale o corrente \(0\.0\.\.=100\.0\)\. Defaults to 50\.0\.$', '${1}Initial or current percentage size (0.0..=100.0). Defaults to 50.0.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione percentuale massima consentita\. Defaults to 90\.0\.$', '${1}Maximum allowed percentage size. Defaults to 90.0.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Dimensione percentuale minima consentita\. Defaults to 10\.0\.$', '${1}Minimum allowed percentage size. Defaults to 10.0.', "regex"],
        ['(?m)^([ \t]*///[ \t]*)Lista di tutte le azioni disponibili\.$', '${1}List of all available actions.', "regex"],

        # Recurring inline `//` comments in crate/src/
        ['(?m)^([ \t]*//[ \t]*)Avatar autore con icona sovrapposta$', '${1}Author avatar with overlaid icon', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Stile di sfondo dinamico per iniziali se non c''è immagine$', '${1}Dynamic background style for initials when no image is provided', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Risoluzione colore in base al trend$', '${1}Color resolution based on trend', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Spazi o altri caratteri$', '${1}Spaces or other characters', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Filtra le azioni in base alla query$', '${1}Filter actions based on the query', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Normalizza active_index per prevenire overflow senza mutare nel body$', '${1}Normalize active_index to prevent overflow without mutating in the body', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Gestore eventi da tastiera nativo / globale quando il palette è aperto$', '${1}Native / global keyboard event handler when the palette is open', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Lista delle azioni$', '${1}Action list', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Footer con legenda navigazione$', '${1}Footer with navigation legend', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Converti da Domenica=0 a Lunedì=0 \.\.\. Domenica=6$', '${1}Convert from Sunday=0 to Monday=0 ... Sunday=6', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Helper per componenti \(RS-05\)$', '${1}Component helpers (RS-05)', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Livello 2: Configurazione dei componenti$', '${1}Level 2: Component configuration', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Bullet circolare con icona opzionale$', '${1}Circular bullet with optional icon', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Pulsanti Centrali di Controllo$', '${1}Center Control Buttons', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Sposta tutti da source a target$', '${1}Move all from source to target', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Sposta tutti da target a source$', '${1}Move all from target to source', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Testo principale e sublabel$', '${1}Primary text and sublabel', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Icona del nodo$', '${1}Node icon', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Pulsante chevron per espansione se ha figli$', '${1}Chevron button to expand if it has children', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Slice renderizzata traslata alla posizione corrente$', '${1}Rendered slice translated to the current position', "regex"],
        ['(?m)^([ \t]*//[ \t]*)Elemento fantasma che simula l''intera altezza dello scorrimento$', '${1}Phantom element simulating the full scroll height', "regex"],
    ]
}

def showcase-i18n-rules [] {
    [
        # Recurring UI labels, feedback, and headings across showcase/src/pages/*.rs
        ["\"Snippet RSX copiato negli appunti\"", "\"RSX snippet copied to clipboard\"", "literal"],
        ["\"Copiato IconKind::{name}\"", "\"Copied IconKind::{name}\"", "literal"],
        ["\"Nessun nodo selezionato\"", "\"No node selected\"", "literal"],
        ["\"Tutti i sistemi operativi\"", "\"All systems operational\"", "literal"],
        ["\"Nuovo Deploy\"", "\"New Deploy\"", "literal"],
        ["\"Modalità Scheda:\"", "\"Card Mode:\"", "literal"],
        ["\"Dot Pulsante\"", "\"Pulsing Dot\"", "literal"],
        ["\"Stato Reattivo:\"", "\"Reactive State:\"", "literal"],
        ["\"Stato Reattivo Switch:\"", "\"Switch Reactive State:\"", "literal"],
        ["\"Dimensione SegmentedControl:\"", "\"SegmentedControl Size:\"", "literal"],
        ["\"Luminosità Display con Tacche\"", "\"Display Brightness with Marks\"", "literal"],
        ["\"Mostra Tooltip Valore\"", "\"Show Value Tooltip\"", "literal"],
        ["\"Modalità Telemetria Avanzata\"", "\"Advanced Telemetry Mode\"", "literal"],
        ["\"Modalità Sviluppatore\"", "\"Developer Mode\"", "literal"],
        ["\"Opzione Bloccata (Disabled)\"", "\"Locked Option (Disabled)\"", "literal"],
        ["\"Ricerca Preset\"", "\"Preset Search\"", "literal"],
        ["\"Caricamento Asincrono\"", "\"Async Loading\"", "literal"],
        ["\"Specifiche Parametri API per Componente\"", "\"Component API Parameter Specifications\"", "literal"],
        ["\"Stati Particolari: Disabilitato, Errore e Loading\"", "\"Special States: Disabled, Error, and Loading\"", "literal"],
        ["\"Supporto integrato a feedback visivo e stati transitori\"", "\"Built-in support for visual feedback and transient states\"", "literal"],
        ["\"Funzionalità Disponibili\"", "\"Available Features\"", "literal"],
        ["\"Funzionalità Assegnate\"", "\"Assigned Features\"", "literal"],
        ["\"Componenti da Integrare\"", "\"Components to Integrate\"", "literal"],
        ["\"Componenti Attivi\"", "\"Active Components\"", "literal"],
        ["\"Tema importato con successo!\"", "\"Theme imported successfully!\"", "literal"],
        ["\"JSON del tema copiato negli appunti!\"", "\"Theme JSON copied to clipboard!\"", "literal"],
        ["\"Colore Primario (PrimaryColor):\"", "\"Primary Color (PrimaryColor):\"", "literal"],
        ["\"Colore Primario Custom (HEX Libero):\"", "\"Custom Primary Color (Free HEX):\"", "literal"],
        ["\"Nome Colore:\"", "\"Color Name:\"", "literal"],
        ["\"Stile di Elevazione (Shadows):\"", "\"Elevation Style (Shadows):\"", "literal"],
        ["\"Testo badge...\"", "\"Badge text...\"", "literal"],
        ["\"Cerca nel testo...\"", "\"Search in text...\"", "literal"],
        ["\"Opzioni Fondo (Up)\"", "\"Bottom Options (Up)\"", "literal"],
        ["\"Finestra chiusa\"", "\"Window closed\"", "literal"],
        ["\"\\\"Chiudi\\\"\"", "\"\\\"Close\\\"\"", "literal"],
        ["\"\\\"Copiato!\\\"\"", "\"\\\"Copied\\\"\"", "literal"],
        ["\"\\\"Seleziona un'opzione...\\\"\"", "\"\\\"Select an option...\\\"\"", "literal"],
        ["\"Errore di Rete (Danger)\"", "\"Network Error (Danger)\"", "literal"],
        ["\"L'alert è stato chiuso.\"", "\"The alert has been dismissed.\"", "literal"],
        ["\"Includi Icone Vettoriali\"", "\"Include Vector Icons\"", "literal"],
        ["\"Tutti (5)\"", "\"All (5)\"", "literal"],
        ["\"Sicurezza & Cifratura\"", "\"Security & Encryption\"", "literal"],

        # Small-page complete cleanups (verified line-by-line)
        # affix.rs
        ["\"Angolo di ancoraggio fisso nella viewport (BottomRight, BottomLeft, TopRight, TopLeft)\"", "\"Fixed viewport anchor corner (BottomRight, BottomLeft, TopRight, TopLeft)\"", "literal"],
        ["\"Soglia minima di scroll della pagina in pixel per attivare la visibilità dell'elemento\"", "\"Minimum page scroll threshold in pixels to reveal the element\"", "literal"],
        ["\"Pulsante autonomo con scroll fluido a inizio pagina (window.scrollTo)\"", "\"Standalone button with smooth scroll to top of page (window.scrollTo)\"", "literal"],
        ["\"Contenitore fisso in overlay a coordinate assolute dello schermo con attivazione condizionale allo scroll e componente rapido BackToTop.\"", "\"Fixed overlay container anchored to absolute screen coordinates with scroll-triggered visibility and a quick BackToTop component.\"", "literal"],
        ["\"Il componente Affix fissa qualsiasi elemento a una posizione della viewport. Il pulsante BackToTop rileva lo scroll verticale della pagina ed effettua uno scroll fluido verso l'alto.\"", "\"The Affix component pins any element to a viewport corner. The BackToTop button detects vertical page scroll and smoothly scrolls back to the top.\"", "literal"],

        # alerts.rs
        ["\"Intestazione in grassetto evidenziata con il colore della variante\"", "\"Bold heading highlighted with the variant color\"", "literal"],
        ["\"Se specificato, mostra un pulsante X per chiudere o nascondere l'alert\"", "\"When provided, renders an X button to dismiss or hide the alert\"", "literal"],
        ["\"La versione 0.7.1 di Dioxus è ora supportata.\"", "\"Dioxus version 0.7.1 is now supported.\"", "literal"],
        ["\"Riquadri di avviso e notifica con icone SVG vettoriali native, bordo laterale di accento e supporto a chiusura dismissibile.\"", "\"Alert and notification callouts with native vector SVG icons, an accent side border, and dismissible close support.\"", "literal"],
        ["\"Tutti i moduli dell'ecosistema shadow-design sono configurati e operativi con feature flags indipendenti.\"", "\"All shadow-design ecosystem modules are configured and operational with independent feature flags.\"", "literal"],
        ["\"La suite include componenti nativi senza alcuna dipendenza CSS pesante o icone esterne.\"", "\"The suite includes native components without heavy CSS dependencies or external icon packs.\"", "literal"],

        # app_shell.rs
        ["\"Classi CSS/SCSS addizionali applicate alla radice del layout master\"", "\"Additional CSS/SCSS classes applied to the master layout root\"", "literal"],

        # attachment_cards.rs
        ["\"Dimensione file (es. '4.2 MB • Cifrato'), estensione o ruolo utente\"", "\"File size (e.g. '4.2 MB • Encrypted'), extension, or user role\"", "literal"],
        ["\"Avatar tondo sulla sinistra (supporta SvgIcon, immagine o Avatar nativo)\"", "\"Circular avatar on the left (supports SvgIcon, image, or native Avatar)\"", "literal"],
        ["\"Handler per il pulsante 'Scarica' con icona download integrata\"", "\"Handler for the 'Download' button with built-in download icon\"", "literal"],
        ["\"Handler per il pulsante 'Condividi' con icona share integrata\"", "\"Handler for the 'Share' button with built-in share icon\"", "literal"],
        ["\"Snapshot ledger cifrato con verifica di integrità SHA3.\"", "\"Encrypted ledger snapshot with SHA3 integrity verification.\"", "literal"],
        ["\"Scheda per allegati multimediali, documenti e profili in chat con avatar circolare a sinistra, intestazione a destra, e area azioni/descrizione inferiore.\"", "\"Card for media attachments, documents, and chat profiles with a circular left avatar, right header, and bottom actions/description area.\"", "literal"],
        ["\"Chiave pubblica post-quantum verificata sulla rete beacon.\"", "\"Post-quantum public key verified on the beacon network.\"", "literal"],

        # badges.rs
        ["\"Testo visualizzato all'interno del badge\"", "\"Text displayed inside the badge\"", "literal"],
        ["\"Mostra un indicatore circolare con micro-animazione pulsante\"", "\"Displays a circular dot indicator with a pulsing micro-animation\"", "literal"],
        ["\"Bagliore semantico coordinato con il colore della variante\"", "\"Semantic glow coordinated with the variant color\"", "literal"],
        ["\"Etichette di stato e indicatori a pillola con supporto a micro-pulsazioni e forme rettangolari o arrotondate.\"", "\"Status labels and pill indicators supporting pulsing dots and rectangular or rounded shapes.\"", "literal"],
        ["\"Anteprima comparativa di tutti gli stati e combinazioni grafiche\"", "\"Comparative preview of all states and visual combinations\"", "literal"],

        # charts.rs
        ["\"Definizione serie con etichette, colori ed eventuale tratteggio dashed\"", "\"Series definition with labels, colors, and optional dashed stroke\"", "literal"],
        ["\"Abilita popover di hover con valori formattati in tempo reale\"", "\"Enables hover popover with live formatted values\"", "literal"],
        ["\"Suite completa di grafici vettoriali SVG nativi in Rust per Dioxus 0.7: zero dipendenze JavaScript esterne, rendering reattivo e glow coordinato con il tema.\"", "\"Complete suite of native Rust SVG vector charts for Dioxus 0.7: zero external JavaScript dependencies, reactive rendering, and theme-coordinated glow.\"", "literal"],

        # close_button.rs
        ["\"Dimensione del pulsante (Sm = 24px, Md = 32px, Lg = 40px)\"", "\"Button size (Sm = 24px, Md = 32px, Lg = 40px)\"", "literal"],
        ["\"Disabilita il pulsante e blocca le interazioni\"", "\"Disables the button and blocks interactions\"", "literal"],
        ["\"Pulsante di chiusura standardizzato con icona 'X' e feedback tattile, coerente su modali, notifiche toast, drawer e schede.\"", "\"Standardized close button with an 'X' icon and tactile feedback, consistent across modals, toast notifications, drawers, and cards.\"", "literal"],

        # context_menu.rs
        ["\"Area interattiva che intercetta il click destro del mouse alle coordinate del puntatore\"", "\"Interactive area that intercepts right-click events at pointer coordinates\"", "literal"],
        ["\"Pannello menu ancorato a coordinate fisse con z-index 1000 e chiusura automatica\"", "\"Menu panel anchored at fixed coordinates with z-index 1000 and auto-dismiss\"", "literal"],
        ["\"Voce d'azione con supporto per icone, scorciatoie da tastiera e variante distruttiva\"", "\"Action item supporting icons, keyboard shortcuts, and a destructive variant\"", "literal"],
        ["\"Menu a tendina contestuale richiamato dal click destro del mouse alle coordinate precise del puntatore, con supporto per scorciatoie, checkbox e azioni distruttive.\"", "\"Contextual dropdown menu triggered by right-click at exact pointer coordinates, supporting shortcuts, checkboxes, and destructive actions.\"", "literal"],
        ["\"Fai click con il tasto destro del mouse ovunque all'interno di questo riquadro per aprire il menu Shadow.\"", "\"Right-click anywhere inside this box to open the Shadow context menu.\"", "literal"],

        # copy_button.rs
        ["\"Testo da copiare negli appunti di sistema\"", "\"Text to copy to the system clipboard\"", "literal"],
        ["\"Durata in millisecondi dello stato di conferma 'Copiato!'\"", "\"Duration in milliseconds of the 'Copied' confirmation state\"", "literal"],
        ["\"Etichetta testuale opzionale affiancata all'icona di copia\"", "\"Optional text label displayed next to the copy icon\"", "literal"],
        ["\"Mostra esclusivamente l'icona compatta senza etichetta\"", "\"Shows only the compact icon without a label\"", "literal"],
        ["\"Pulsante di interazione con la clipboard di sistema, con feedback visivo temporizzato 'Copiato!' e transizione fluida all'icona di spunta.\"", "\"System clipboard button with timed 'Copied' visual feedback and smooth transition to a check icon.\"", "literal"],

        # dropdown.rs
        ["\"Direzione di ancoraggio: BottomRight, BottomLeft, TopRight, TopLeft (ideale vicino ai bordi della card)\"", "\"Anchor direction: BottomRight, BottomLeft, TopRight, TopLeft (ideal near card edges)\"", "literal"],
        ["\"Singola voce di menu con supporto a icona, colore danger ed handler onclick\"", "\"Single menu item supporting an icon, danger color, and onclick handler\"", "literal"],
        ["\"Menu contestuali ancorati al trigger con z-index prioritario (z-[1000]), apertura bidirezionale (Top / Bottom) per non uscire dalla vista a fondo card, e chiusura automatica click-outside.\"", "\"Trigger-anchored contextual menus with elevated z-index (z-[1000]), bidirectional opening (Top / Bottom) to stay visible near card bottoms, and automatic click-outside dismiss.\"", "literal"],

        # highlight.rs
        ["\"Shadow Design è una suite di componenti modulari per Dioxus 0.7. L'architettura Shadow garantisce micro-interazioni tattili, zero-bloat e stile cyberpunk.\"", "\"Shadow Design is a modular component suite for Dioxus 0.7. The Shadow architecture delivers tactile micro-interactions, zero bloat, and cyberpunk styling.\"", "literal"],
        ["\"Testo di input sorgente in cui individuare i frammenti\"", "\"Source input text to search for matching fragments\"", "literal"],
        ["\"Termine o token da evidenziare all'interno della stringa\"", "\"Term or token to highlight inside the string\"", "literal"],
        ["\"Colore personalizzato per lo sfondo del marker <mark>\"", "\"Custom background color for the <mark> marker\"", "literal"],
        ["\"Evidenzia visivamente occorrenze di testo o query di ricerca tramite tag <mark> integrati con supporto case-insensitive e stili ad alto contrasto.\"", "\"Visually highlights text occurrences or search queries via built-in <mark> tags with case-insensitive matching and high-contrast styling.\"", "literal"],

        # hover_card.rs
        ["\"Ritardo in millisecondi prima della chiusura quando il cursore esce dall'area\"", "\"Delay in milliseconds before closing when the cursor leaves the area\"", "literal"],
        ["\"Ecosistema di componenti ad alte prestazioni per Dioxus 0.7.\"", "\"High-performance component ecosystem for Dioxus 0.7.\"", "literal"],
        ["\"Scheda di preview contestuale ricca attivata al passaggio del cursore (hover) con ritardi configurabili e persistenza su interazione.\"", "\"Rich contextual preview card triggered on hover with configurable delays and interaction persistence.\"", "literal"],
        ["\"Passa il cursore sulla menzione sottostante per visualizzare l'anteprima del profilo. Il card rimane interattivo consentendo di cliccare pulsanti o link al suo interno.\"", "\"Hover over the mention below to view the profile preview. The card remains interactive so you can click buttons or links inside.\"", "literal"],
        ["\"Laboratorio di ricerca e sviluppo specializzato in architetture Rust & Dioxus web/desktop.\"", "\"Research and development lab specializing in Rust & Dioxus web/desktop architectures.\"", "literal"],
        ["\" componenti\"", "\" components\"", "literal"],

        # scroll_area.rs
        ["\"Evento di sicurezza registrato nel blocco #{1000 + i}\"", "\"Security event recorded in block #{1000 + i}\"", "literal"],
        ["\"Handshake crittografico PQ completato con successo (0.84ms)\"", "\"PQ cryptographic handshake completed successfully (0.84ms)\"", "literal"],

        # segmented_controls.rs
        ["\"Elenco delle opzioni selezionabili con chiave, etichetta e icona opzionale\"", "\"List of selectable options with key, label, and optional icon\"", "literal"],
        ["\"Signal reattivo bidirezionale collegato al valore dell'opzione selezionata\"", "\"Two-way reactive signal bound to the selected option value\"", "literal"],
        ["\"Dimensione del controllo (Sm, Md, Lg)\"", "\"Control size (Sm, Md, Lg)\"", "literal"],
        ["\"Disabilita tutte le interazioni sul selettore\"", "\"Disables all interactions on the selector\"", "literal"],
        ["\"Modalità Storage: [{storage_val}]\"", "\"Storage Mode: [{storage_val}]\"", "literal"],

        # switch.rs
        ["\"Signal reattivo che controlla e riflette lo stato attivo/inattivo dello switch\"", "\"Reactive signal controlling and reflecting the switch on/off state\"", "literal"],
        ["\"Abilita banner di debug e ispezione delle rotte in tempo reale\"", "\"Enables debug banner and live route inspection\"", "literal"],

        # tabs.rs
        ["\"Contenitore orizzontale per i pulsanti delle schede con sfondo compatto\"", "\"Horizontal container for tab buttons with compact background\"", "literal"],
        ["\"Singolo pulsante di selezione scheda con supporto a icona e badge\"", "\"Single tab selection button supporting an icon and badge\"", "literal"],
        ["\"Identificatore univoco della scheda (es. \\\"account\\\", \\\"security\\\")\"", "\"Unique tab identifier (e.g. \\\"account\\\", \\\"security\\\")\"", "literal"],
        ["\"Pannello di contenuto visualizzato solo quando corrisponde al tab attivo\"", "\"Content panel rendered only when it matches the active tab\"", "literal"],
        ["\"Navigazione a schede orizzontali stile Mantine con supporto a icone native, badge di notifica e rendering condizionale fluido.\"", "\"Mantine-style horizontal tab navigation supporting native icons, notification badges, and smooth conditional rendering.\"", "literal"],
        ["\"L'autenticazione a due fattori con chiave di sicurezza hardware è raccomandata.\"", "\"Two-factor authentication with a hardware security key is recommended.\"", "literal"],
        ["\"Utilizza questo token nelle tue pipeline CI/CD o da linea di comando.\"", "\"Use this token in your CI/CD pipelines or from the command line.\"", "literal"],

        # transfer_list.rs
        ["\"Grafici nativi senza JS\"", "\"Native JS-free charts\"", "literal"],
        ["\"Modularità estrema Cargo\"", "\"Extreme Cargo modularity\"", "literal"],
        ["\"Segnale reattivo per la colonna degli elementi di origine\"", "\"Reactive signal for the source items column\"", "literal"],
        ["\"Segnale reattivo per la colonna degli elementi assegnati/destinazione\"", "\"Reactive signal for the assigned/target items column\"", "literal"],
        ["\"Mostra campo di ricerca con filtro live in cima a ciascuna colonna\"", "\"Shows a live-filtering search input at the top of each column\"", "literal"],
        ["\"Interfaccia a due colonne affiancate in stile Material UI per trasferire elementi da un elenco di origine a un elenco di destinazione con ricerca e selezione multipla.\"", "\"Material UI-style dual-column interface for transferring items between source and target lists with search and multi-selection.\"", "literal"],

        # typography.rs
        ["\"Scala dimensionale del corpo del testo\"", "\"Body text size scale\"", "literal"],
        ["\"Applica colore attenuato text-zinc-400 per metadati e spiegazioni\"", "\"Applies dimmed text-zinc-400 color for metadata and explanations\"", "literal"],
        ["\"Testo normale per descrizioni e paragrafi.\"", "\"Regular body text for descriptions and paragraphs.\"", "literal"],
        ["\"Componenti per gerarchia testuale, scorciatoie da tastiera e codice inline basati sui font Geist e Geist Mono.\"", "\"Typography hierarchy, keyboard shortcut, and inline code components powered by Geist and Geist Mono.\"", "literal"],
        ["\"Paragrafo Large: eccellente leggibilità su display Retina ad alta densità.\"", "\"Large paragraph: crisp readability on high-density Retina displays.\"", "literal"],
        ["\"Testo attenuato (dimmed): ideale per note a piè di pagina e timestamp.\"", "\"Dimmed text: ideal for footnotes and timestamps.\"", "literal"],
    ]
}

def main [--dry-run] {
    let crate_files = (lib crate-rs-files | from json | where {|f| not ($f | str ends-with "locale.rs") })
    let page_files = (lib showcase-rs-files | from json | where {|f| ($f | path dirname | path basename) == "pages" })

    lib-run apply-replacements ($crate_files | to json) ((crate-comment-rules) | to json) --dry-run=$dry_run --label "Crate comments i18n"
    lib-run apply-replacements ($page_files | to json) ((showcase-i18n-rules) | to json) --dry-run=$dry_run --label "Showcase pages i18n"
}
