---
name: jhintux-brand
description: >-
  Restyle the jhintux portfolio to the JHINTUX.DEV UI system. Use when editing
  this repo's UI, layout, colors, type, buttons, cards, inputs, badges, project
  pages, or project previews, or when the user mentions branding, Figma, sand,
  brick, forest, ink, paper, clay, slate, or ember.
---

# JHINTUX brand

Two sources, in this order:

1. Figma file [JHINTUX.DEV — Project Preview System](https://www.figma.com/design/ZqaPwGqXJzWYiO345ofm91/JHINTUX.DEV-%E2%80%94-Project-Preview-System?node-id=2-12), fileKey `ZqaPwGqXJzWYiO345ofm91`, page Foundations (`0:1`), frame `2:12`. Re-read it with `get_design_context` before a visual refactor. Node `2:35` does not resolve. The open file has no other page.
2. The UI Components sheet the user supplied as a screenshot. Its footer reads "JHINTUX web components · from Foundations + CLAY/SLATE/EMBER". That sheet adds clay, slate, and ember, plus buttons, inputs, cards, badges, and chips. Hex values printed on the sheet are exact. Radius and padding are visual and should be replaced if the frame later appears in Figma.

No dark theme. Do not invent a ninth color. The disabled button fill is unlabeled: use `bg-slate/20 text-slate`.

## Tokens

Defined in `tailwind.css`. Use the utilities, not hex in components.

| Token | Hex | Role |
| --- | --- | --- |
| sand | `#dcc9a9` | Elevated card surface |
| brick | `#b83a2d` | Danger, error, brick badge |
| forest | `#4e6851` | Primary button, descriptions, eyebrows, focus ring |
| ink | `#11120f` | Headlines, secondary border, default link |
| paper | `#f4efe6` | Page background, default card, button label on fills |
| clay | `#e8d8c9` | Default card border, default chip |
| slate | `#4b607f` | Default input border, slate badge |
| ember | `#f3701e` | Link hover underline, ember badge fill. Never text on paper: contrast is about 2.5:1 |

Utilities: `bg-sand`, `text-forest`, `border-clay`, and the same pattern for the rest. Also `font-display` (Manrope), `font-brand-mono` (IBM Plex Mono), `rounded-swatch` (10px). `bg-slate` is this brand color. Do not use `slate-500` or any other numbered slate step.

Fonts load in `src/main.rs`. Body copy still uses DM Sans until a page is restyled. When you restyle a surface, switch it to these families and drop DM Sans / DM Mono from that surface.

## Type

| Role | Family | Size | Color | Notes |
| --- | --- | --- | --- | --- |
| Wordmark | Manrope ExtraBold | 64px | ink | `font-display font-extrabold` |
| Sheet title | Manrope ExtraBold | ~48px | ink | "UI COMPONENTS" |
| Headline | Manrope ExtraBold | 48px | ink | Project title |
| Description | Manrope Regular | 22px | forest | One or two sentences |
| Eyebrow | IBM Plex Mono SemiBold | 16px | forest | Uppercase, `tracking-[2.4px]`. Sheet sections use `A / COLOR TOKENS` |
| Meta | IBM Plex Mono SemiBold | 13–15px | forest or brick | Dates, levels, labels. Brick for errors |
| Swatch label | IBM Plex Mono SemiBold | 13px | ink | Name, then the hex on a second line |

Foundations page padding is 72px. Stacked sections gap 48px.

## Components

Build these in Dioxus 0.7 RSX. Reuse them. Do not restyle a one-off with raw zinc classes.

Buttons, `rounded-lg`:

- Primary: `bg-forest text-paper`
- Secondary: `bg-paper text-ink border border-ink`
- Danger: `bg-brick text-paper`
- Quiet: `text-forest` with no fill
- Disabled: `bg-slate/20 text-slate cursor-not-allowed`

Inputs, paper fill, `rounded-lg`:

- Default: `border-slate`, placeholder ink
- Focus: `border-forest`
- Error: `border-brick`, helper `text-brick font-brand-mono tracking-[2.4px]` reading `ERROR / …`

Cards, `rounded-xl`:

- Default: `bg-paper border border-clay`. Title ink, body forest, meta forest mono
- Elevated, for a featured project: `bg-sand`

Badges are pills (`rounded-full`) with paper text: `bg-brick`, `bg-forest`, `bg-slate`. `bg-ember` takes ink text.

Chips are pills. Default: `bg-clay text-ink`. Selected: `bg-forest text-paper`.

Links: ink, with an ember underline on hover. Use `TEXT_LINK_CLASS` from `src/components/brand.rs`.

Labels on the sheet such as `CARD / PAPER + CLAY`, `CARD / SAND SURFACE` and `HOVER / EMBER` name the specimen. Never print them on the site.

## Refactor a surface

1. Read this skill.
2. Replace `zinc`, `orange`, `blue`, and `emerald` on that surface with the utilities above.
3. Remove `dark:` color classes from the properties you change.
4. Shell (`assets/styling/main.css` body, `PortfolioNav`): `bg-paper text-ink`.
5. `SectionLabel` becomes the forest mono eyebrow.
6. `PortfolioTag` becomes a chip (`bg-clay text-ink`), not a per-technology color.
7. A featured project uses the elevated sand card. Other projects use the paper + clay card.
8. Leave `/admin-*` alone until those frames exist. The public Learn pages and `.learn-md` already follow this guide.

Order: body and `PortfolioNav`, then `SectionLabel`, `PortfolioTag`, `Footer`, then `src/views/home.rs`, then `src/views/projects.rs`. Home and `/projects` render `ProjectCard` from Contentful.

## Project previews

A published project needs a headline, a forest description, a mono meta line, and an image. The card frame exists on the UI Components sheet. The image slot does not. Do not invent the image treatment. The line "Send multiple tokens. One transaction." is a voice sample, not a project to publish.

## Do not

- Add a hex color that is not in the table.
- Use ink as the primary button. Primary is forest.
- Keep orange, except where the design uses ember (`#f3701e`).
- Treat the shadcn tokens in `tailwind.css` as the portfolio brand. Those stay for admin.
- Copy React from `get_design_context` into this repo. Adapt it to Dioxus 0.7 and these utilities.
