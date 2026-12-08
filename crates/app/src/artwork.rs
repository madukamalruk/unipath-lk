//! Lightweight inline SVG illustrations from the design system.
//! Uses CSS classes from tokens/app.css (no inline styles).

use leptos::prelude::*;

#[component]
pub fn PathwaysArt() -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            class="route-art"
            viewBox="0 0 480 300"
            role="img"
            aria-labelledby="route-art-title route-art-desc"
        >
            <title id="route-art-title">"Four routes after A/L"</title>
            <desc id="route-art-desc">
                "Sri Lankan A/L results can lead to a state university, an HND or diploma, a private degree, or a vocational route."
            </desc>
            <path
                class="route-grid"
                fill="none"
                d="M24 12v276m48-276v276m48-276v276m48-276v276m48-276v276m48-276v276m48-276v276m48-276v276m48-276v276m48-276v276M12 30h456M12 70h456M12 110h456M12 150h456M12 190h456M12 230h456M12 270h456"
            />
            <path
                class="route-lines"
                fill="none"
                stroke-width="1.5"
                d="M152 150h24c45 0 42-37 83-37h33m-116 37c45 0 42 37 83 37h33m-116-37c52 0 35 111 83 111h33"
            />
            <path
                class="route-line-primary"
                fill="none"
                stroke-width="2"
                d="M152 150h24c52 0 35-111 83-111h33"
            />
            <circle class="route-junction" cx="176" cy="150" r="3" />
            <circle class="route-end-primary" cx="277" cy="39" r="3" />
            <g class="route-junction">
                <circle cx="277" cy="113" r="3" />
                <circle cx="277" cy="187" r="3" />
                <circle cx="277" cy="261" r="3" />
            </g>
            <rect class="route-entry" x="17" y="117" width="135" height="66" rx="9" />
            <path
                class="route-entry-icon"
                fill="none"
                stroke-width="1.6"
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M35 136h11v19H35c-2 0-3-1-3-3v-13c0-2 1-3 3-3Zm-3 15h14m-10-11h5m-5 4h5"
            />
            <text class="route-entry-label" x="56" y="148" font-size="18" font-weight="700">
                "A/L results"
            </text>
            <text class="route-entry-note" x="56" y="165" font-size="11">
                "Start here"
            </text>
            <rect class="route-node route-node-primary" x="292" y="12" width="172" height="54" rx="8" />
            <rect class="route-node" x="292" y="86" width="172" height="54" rx="8" />
            <rect class="route-node" x="292" y="160" width="172" height="54" rx="8" />
            <rect class="route-node" x="292" y="234" width="172" height="54" rx="8" />
            <g class="route-node-icon" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
                <path d="m305 37 8-4 8 4m-15 2h14m-12 0v5m5-5v5m5-5v5m-13 2h16" />
                <path d="m305 112 8-4 8 4-8 4Zm3 2v4h10v-4" />
                <path d="M307 194v-12h8v12m0-8h4v8m-14 0h16m-11-8h2m-2 4h2" />
                <path d="m307 263 8-8a3 3 0 0 0 5 4l-8 8a3 3 0 0 1-5-4Z" />
            </g>
            <g class="route-node-label" font-size="16" font-weight="650">
                <text x="329" y="44">"State university"</text>
                <text x="329" y="118">"HND or diploma"</text>
                <text x="329" y="192">"Private degree"</text>
                <text x="329" y="266">"Vocational"</text>
            </g>
        </svg>
    }
}

#[component]
pub fn EmptyShortlistArt() -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            class="empty-art"
            viewBox="0 0 220 128"
            role="img"
            aria-labelledby="empty-art-title"
        >
            <title id="empty-art-title">"An empty shortlist passbook"</title>
            <circle class="art-wash" cx="110" cy="64" r="55" />
            <path
                class="art-hairline"
                fill="none"
                d="M29 105h162M42 38h16m-8-8v16m118 29h13m-6.5-6.5v13"
            />
            <rect
                class="art-sheet"
                x="69"
                y="27"
                width="82"
                height="73"
                rx="8"
                transform="rotate(-8 110 64)"
            />
            <rect class="art-sheet" x="74" y="22" width="78" height="80" rx="8" />
            <path
                class="art-detail"
                fill="none"
                stroke-width="1.5"
                stroke-linecap="round"
                d="M85 22v80m11-60h34m-34 9h34m-34 9h23m-23 20h14"
            />
            <circle class="art-stamp" cx="145" cy="80" r="19" />
            <path
                class="art-stamp-line"
                fill="none"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
                d="M140 72h10v15l-5-3.5-5 3.5z"
            />
        </svg>
    }
}

#[component]
pub fn RetakeArt() -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            class="retake-art"
            viewBox="0 0 440 156"
            role="img"
            aria-labelledby="retake-art-title retake-art-desc"
        >
            <title id="retake-art-title">"Direct route and retake sequence"</title>
            <desc id="retake-art-desc">
                "The direct route is to apply with current results and start if admitted. The retake sequence is to prepare, sit A/L again, then reassess options using the new results."
            </desc>
            <rect class="art-wash" x="1" y="1" width="438" height="154" rx="12" />
            <g class="retake-lane" font-size="14" font-weight="650">
                <text x="18" y="30">"Direct route"</text>
                <text x="18" y="104">"Retake route"</text>
            </g>
            <path class="art-hairline" fill="none" d="M18 79h404" />
            <path class="retake-wire" fill="none" stroke-width="2" stroke-linecap="round" d="M18 50h404M18 124h189" />
            <path
                class="retake-wire-secondary"
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                stroke-dasharray="2 5"
                d="M207 124h215"
            />
            <g class="retake-point">
                <circle cx="88" cy="50" r="4" />
                <circle cx="340" cy="50" r="4" />
                <circle cx="88" cy="124" r="4" />
                <circle cx="207" cy="124" r="4" />
                <circle cx="340" cy="124" r="4" />
            </g>
            <g class="retake-step" text-anchor="middle" font-size="13">
                <text x="88" y="69">"Apply"</text>
                <text x="340" y="69">"Start if admitted"</text>
                <text x="88" y="143">"Prepare"</text>
                <text x="207" y="143">"Sit A/L again"</text>
                <text x="340" y="143">"Review options"</text>
            </g>
        </svg>
    }
}
