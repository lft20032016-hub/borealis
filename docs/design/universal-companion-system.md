# Universal Companion System

This design extends Borealis's existing Companion model. It must preserve generic pets, mounts, familiars, hirelings, and feature-granted companions while supporting arbitrary content-defined companion progression.

## Current implementation status

The companion framework includes backward-compatible trait metadata:

- Saved companion traits now support an optional source identifier and structured effect payloads.
- The lenient character loader preserves unknown trait fields for forward compatibility.
- Companion validation preserves source/effect metadata and bounds the source length, effect count, and individual effect payload size.
- The API and character snapshot DTO carry source/effect metadata through to the UI.
- The Companion tab shows source/effect metadata and separates feature-granted traits from editable custom traits.
- The Homebrew Creator now has a `companion_trait` rule for automatically granting a named trait to all, the feature-granted companion, or manually added companions.
- The Creator rule can optionally include one structured statistic modifier.
- Active class/subclass/feat content rules are projected into the Companion tab and character-sheet companion data.
- Regression tests cover persistence, rule validation, trait projection, and the first effect family.

The first interpreted effect family is `stat_bonus`, with bounded integer bonuses to AC, hit points, speed, and the six ability scores. These are applied to derived companion statistics before skill/save projections are calculated. Unknown effect kinds or unsupported targets remain stored and visible but are not applied. This is an initial effect family, not full effect-system coverage.

Selectable improvements and per-companion selection groups are implemented; additional mechanical effect families can be added incrementally.

## Core concepts

Keep these concepts distinct in content and runtime data:

- **Companion trait**: a named, source-aware characteristic or ability. It may be descriptive or carry structured mechanical effects.
- **Companion improvement**: a selectable or automatically granted application of one or more traits, with optional cost, prerequisites, level gates, stacking rules, and target scope.
- **Companion feature**: a class, subclass, feat, or other feature that grants traits, unlocks improvement choices, changes progression, or grants companion capabilities.
- **Companion progression**: rules for how a companion's statistics and available improvements change with character level.
- **Companion notes**: freeform player text with no mechanical interpretation.

## Trait sources

The Companion tab should distinguish:
1. Creature traits supplied by the selected creature's stat block.
2. Feature-granted traits supplied by class/subclass/feat content.
3. Selected improvements chosen through a feature's selection group.
4. User-created custom traits.
5. Freeform notes, stored separately.

Every non-custom trait should retain its source reference so the UI can explain why it is present. Derived traits should not be copied into the character's editable custom-trait list.

## Mechanical effects

Traits may contain typed effects rather than relying on prose parsing. The effect model should be extensible and validated centrally. Initial effect families should cover:
- Ability scores and ability checks.
- AC, maximum/current HP, Hit Dice, and temporary HP.
- Movement modes and speed.
- Skills and saving throws.
- Attacks, damage, actions, reactions, and multiattack.
- Resistances, immunities, vulnerabilities, and conditions.
- Senses, proficiencies, languages, and carrying capacity.

Effects need explicit stacking/override semantics and a clear source. Unsupported effects must remain visible as rules text rather than silently disappearing.

## Homebrew Creator

Class and subclass authors need a Companion Feature authoring workflow that can:
- Grant or modify a companion.
- Define traits and improvements.
- Grant improvements automatically or offer a selection group.
- Set prerequisites, level gates, costs, and whether an improvement can be selected repeatedly.
- Define a shared improvement budget, reusing the selection-budget system.
- Target one chosen companion, all companions, or companions matching a declared category/type.
- Define progression breakpoints and retroactive application to newly acquired companions.

The Creator should expose structured fields and validation; authors should not need to hand-edit JSON or write code.

## Runtime and UI

The existing Companion tab remains the single general-purpose companion manager. It should display relevant sections only:
- Overview and creature statistics.
- Creature, granted, selected, and custom traits.
- Improvements and progression.
- Equipment and bonded items when applicable.
- Vessel/summoning controls when applicable.
- Combat actions and commands when applicable.
- Freeform notes.

The Play tab and character sheet should consume the same derived companion snapshot. Do not maintain duplicate UI-side counters or independently recalculate effects.

## Compatibility and invariants

- Existing saved characters with `customTraits`, notes, portraits, and AC/HP/speed bonuses must continue to load unchanged.
- Generic manually added companions must remain supported.
- Existing creature stat-block traits must remain distinguishable from user edits.
- Class progression and companion caps must be feature-defined, not hardcoded globally.
- Multiple feature-granted companions must use stable selection-slot identities and independent persistent play state and edits. Clearing a selection must not transfer its edits to another companion.
- Removing or replacing a granting feature must recalculate derived grants without deleting unrelated user-authored notes or traits.

## Generic acceptance targets

Test with original or SRD-only content: a feature offering several companion selections,
independent companion improvement choices with a shared budget, class-level scaled stats,
resources and spells, action costs, and an optional shared rest. Companion display must include
every filled selection slot and preserve each slot's independent edits after save/reload.

## Implementation sequence

1. Define backward-compatible content and character data models.
2. Add typed trait effects and derived companion snapshots.
3. Add Homebrew Creator authoring for companion features, traits, improvements, and progression.
4. Connect improvement choices to shared selection budgets.
5. Integrate derived data into Companion tab, Play tab, and character sheet.
6. Verify generic companion content and SRD-only test fixtures.
7. Add migration, persistence, progression, and rules-conformance tests.

## Individual and group targeting

All existing companion trait, resource, spell and improvement-budget rules accept the same
`target` selector. The original `all`, `granted`, and `added` values retain their meanings.

| Selector | Meaning |
| --- | --- |
| `slot:ID_EXAMPLE_BOND:0:1` | First companion selection from rule index 0 of the Bond element. |
| `group:ID_EXAMPLE_BOND` | Every companion selected through that element's companion slots. |
| `group:ID_EXAMPLE_BOND:0` | Only slots from rule index 0 of that element. |
| `creature:ID_EXAMPLE_WISP` | All companions using that creature's definition. |
| `id:companion-1` | One persistent manually added companion. |
| `selected` | Only the companion purchasing the improvement; use on improvement option rules. |

Rule indices are zero-based; selection ordinals are one-based. The encoded Build slot key may
also include an inventory instance suffix. Do not target by companion display name or list
position. Explicitly target a slot for independently granted features; use a group for
independent purchases from the same budget definition. Each companion has its own balance,
stage/option choices, and resource usage even when the same definition applies to several.
The rule's existing level gate and scaling expression provide content-defined progression.

For example, an original two-companion bond can grant a `companion_improvements` budget
with target `group:ID_EXAMPLE_BOND` and maximum `class_level`. Its option can grant a
`companion_trait` with target `selected`, name "Stone Ward", and effect
`{"stat":"armor_class","value":1}`. Purchasing Stone Ward on one companion never purchases
it on another. A direct trait with target `slot:ID_EXAMPLE_BOND:0:2` applies only to the
second selection, including when its creature is replaced.

The Homebrew Creator's Apply to combo accepts these selectors. Existing saved edits remain
attached to their slot or added companion ID; replacing a creature retains the companion
identity and improvement choices. Existing creature-replacement handling resets transient
combat state for manually replaced creatures. Owner rests always recover each active companion
according to its individual resource recovery rules; the old saved shared-rest flag is retained
for compatibility but is no longer consulted.
