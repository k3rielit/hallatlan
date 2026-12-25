export type CardStatus = 'unchecked' | 'verified' | 'doubtful' | 'rejected';

export interface Tag {
    id: number;
    name: string;
}

export interface Deck {
    id: number;
    name: string;
    description: string | null;
}

export interface Card {
    public_id: string;
    question: string;
    status: CardStatus;
    tags: Tag[];
}

export interface RevealedAnswer {
    answer: string;
    note: string | null;
    source_url: string | null;
}

export interface PageLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    links: PageLink[];
    total: number;
}

export const statusLabels: Record<CardStatus, string> = {
    unchecked: 'Ellenőrizetlen',
    verified: 'Ellenőrzött',
    doubtful: 'Kétes',
    rejected: 'Elvetett',
};

export const statuses = Object.keys(statusLabels) as CardStatus[];

export interface CardFormat {
    width: string;
    height: string;
    corner_radius: string;
}

export interface DesignOption {
    id: number;
    name: string;
}

export interface DesignFace {
    settings: {
        background: string;
        text_color: string;
        weight: string;
        align: string;
        vertical_align: string;
        max_size: string;
        min_size: string;
        left: string;
        top: string;
        right: string;
        bottom: string;
    };
    has_artwork: boolean;
    warnings: string[];
}

export type DuplexMode = 'long_edge' | 'short_edge' | 'manual_long_edge' | 'manual_short_edge';

export interface Paper {
    id: number;
    name: string;
}

export interface Printer {
    id: number;
    name: string;
    paper_size_id: number;
    paper: string;
    duplex_mode: DuplexMode;
    min_margin: string;
    offset_x: string;
    offset_y: string;
    calibrated_at: string | null;
}

export const duplexLabels: Record<DuplexMode, string> = {
    long_edge: 'Automatikus, hosszú él mentén',
    short_edge: 'Automatikus, rövid él mentén',
    manual_long_edge: 'Kézi, hosszú él mentén',
    manual_short_edge: 'Kézi, rövid él mentén',
};

export const duplexModes = Object.keys(duplexLabels) as DuplexMode[];

export const isManual = (mode: DuplexMode) => mode.startsWith('manual');

export type PrintState = 'generated' | 'printed' | 'discarded';

export const printStateLabels: Record<PrintState, string> = {
    generated: 'Megerősítésre vár',
    printed: 'Kinyomtatva',
    discarded: 'Elvetve',
};

export interface PrintRun {
    id: number;
    state: PrintState;
    created_at: string;
    settings: {
        printer: string;
        paper: string;
        design: string;
        duplex_mode: DuplexMode;
        cards: number;
        sheets: number;
    };
}
