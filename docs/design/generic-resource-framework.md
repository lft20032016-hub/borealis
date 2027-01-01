# Generic character resource framework

**Status:** Design proposal for implementation on `jackstable`  
**Scope:** Generic character resources, their lifecycle, and author-defined ability tabs. Existing Psionics data is a compatibility target, not a permanent dedicated feature.
**Content policy:** The framework is rules-system agnostic. Bundled examples and rules text must remain SRD-permitted.

## 1. Problem

Borealis already has useful shared resource machinery: derived `ResourceSnapshot` values, persisted runtime usage, spend/restore commands, and Short Rest / Long Rest recovery. The Psionics work exercised those capabilities with class-level progression, point pools, scaling dice, per-activation limits, and Play-tab controls.

However, the current Psionics integration still contains Psionics-specific assumptions in places where the engine should be resource-generic. In particular, the Tauri Play API recognizes a Psionics resource ID prefix and resolves a spend limit by reading `data.psionics.resource_tracking`. That means another system with the same mechanics would need another special case.

The goal is to keep the useful mechanics and move ownership/configuration into a reusable resource model.

## 2. Design goals

1. Any supported active content element can define or grant a resource: class, subclass, class feature, feat, feat feature, species feature, or another supported element.
2. Resource identity is stable and independent of the content system that introduced it.
3. Resource maximums can be derived from character/class progression.
4. Resources support spending, restoration, and configured recovery through one lifecycle.
5. Activation rules can reference resources without embedding system-specific logic in the Play API.
6. Play presents resources consistently and persists usage across reloads and progression changes.
7. Existing characters and existing resource definitions remain readable during migration.
8. The resource engine does not need to know whether a pool represents Psi Points, mana, stamina, charges, or something else.

## 3. Separation of responsibilities

### Resource definition

Declares what is tracked:
- stable resource key and display name;
- owning element / owner instance;
- tracking mode;
- maximum or progression expression;
- whether it is spendable, counting-up, or informational;
- visibility and display metadata;
- recovery policy.

### Resource state

Stores only character-specific runtime state:
- resource key;
- amount used / amount accumulated;
- optional mode-specific state when genuinely required.

The maximum should normally be derived from current character state, not duplicated as mutable character data. When progression changes, the runtime amount is clamped to the newly derived maximum without resetting unrelated usage.

### Resource operations

A shared service validates and applies:
- spend amount;
- restore amount;
- maximum amount per activation;
- current available amount;
- recovery on Short Rest, Long Rest, or manual-only recovery.

All entry points (Play UI, abilities, spell casting, powers, features, and future integrations) call this service. No API endpoint should infer resource type from a hard-coded ID prefix.

### Activation method

An ability or feature declares how it can be activated. An activation method may:
- cost one or more resources;
- impose a per-activation cap;
- offer multiple payment alternatives;
- have no resource cost;
- combine costs when the rules require it.

The ability defines the action/effect. The resource defines the pool. The activation method connects them.

### Presentation

The Play tab renders resource snapshots and invokes generic operations. A resource's source system may contribute a label or contextual control, but it must not need a separate resource lifecycle implementation.

## 4. Initial resource modes

The initial framework should preserve the two modes already explored by Psionics:

| Mode | Generic behaviour |
|---|---|
| Points with limit | A pool with a progression-derived maximum and a progression-derived maximum spend per activation |
| Scaling dice | A progression-derived die size; optionally an expendable pool of dice/uses |

The model should be extensible, but the first implementation should not introduce speculative modes without a concrete use case. Existing custom Play trackers remain useful for manually maintained counters; they should not be conflated with automatically derived class/feature resources.

## 5. Recovery model

Recovery is a resource property, not a Psionics property.

Initial policies:
- `short_rest`: restore the configured amount on a Short Rest;
- `long_rest`: restore the configured amount on a Long Rest;
- `never` / `manual`: do not restore automatically;
- optionally a configured fixed amount or full recovery, if supported by the existing resource model.

The existing engine rest lifecycle should remain the single place that applies automatic recovery. A resource must not recover twice because it is visible in multiple panels or referenced by multiple abilities.

## 6. Generic activation validation

The existing Play API contains a Psionics-specific spend-limit resolver. Replace this with generic activation validation driven by the resource/activation data attached to the ability or feature.

The generic operation should validate:
1. the resource exists and is active for the character;
2. the requested cost is positive;
3. the current available amount is sufficient;
4. the requested amount does not exceed the activation's configured maximum;
5. the operation is applied atomically to persisted character state.

The resource identifier must be opaque to callers. Callers pass a resource key and an activation context; they do not parse key prefixes to discover mechanics.

## 7. Psionics migration

Existing Psionics data migrates into the generic resource and custom ability-tab framework; the final UI must not require a hardcoded Psionics tab.

Migration mapping:
- `data.psionics.resource_tracking.mode` becomes a generic resource tracking mode.
- Point maximum progression becomes generic resource maximum progression.
- Point spend-limit progression becomes a generic activation limit.
- Scaling-die progression remains a generic scaling value; its optional pool uses the generic resource state.
- Short Rest / Long Rest / manual recovery maps to the generic recovery policy.
- Existing `psionics:<class-id>` identifiers remain readable through a compatibility resolver or migration mapping; saved usage must not be lost.
- The Psionics Play panel should become a consumer of generic resource snapshots and generic spend/restore commands. Creator-defined controls migrate to generic tab/ability definitions. No system-specific control implementation should be required.

The migration must preserve current progression, current usage, rest behaviour, and save compatibility. Do not silently reset resource usage when a character levels up or when the data model changes.

## 8. API and schema direction

The exact serialized schema should be finalized against Borealis's existing `ResourceSnapshot`, resource rules, runtime state, and homebrew creator conventions before implementation. Conceptually, a resource definition needs:

```json
{
  "id": "focus_pool",
  "name": "Focus",
  "mode": "points_with_limit",
  "maximum": [
    { "level": 1, "value": 2 },
    { "level": 3, "value": 6 }
  ],
  "recovery": {
    "type": "short_rest"
  }
}
```

An activation references the resource separately:

```json
{
  "resource_costs": [
    {
      "resource": "focus_pool",
      "cost": 2,
      "maximum_per_activation": 3
    }
  ]
}
```

These examples describe the intended separation, not a finalized schema or a claim that these exact fields are already implemented.

## 9. Compatibility and non-goals

- Do not remove or invalidate the current Psionics data before a compatibility path exists.
- Do not merge custom spell-tracker casting into this framework merely because it spends a tracker. Spellcasting payment options can become a later consumer once the generic resource contract is stable.
- Do not hard-code class names, system names, or resource-name conventions.
- Do not make the resource framework responsible for executing arbitrary free-text ability effects.
- Do not replace the existing selection, grant, or spellcasting systems; the framework supplies resource state and operations.

## 10. Suggested implementation sequence

1. **Core model:** define generic resource definitions, stable identities, and derived resource snapshots.
2. **Lifecycle:** route spend, restore, activation-limit validation, and rest recovery through generic resource services.
3. **Persistence:** preserve existing usage keys and provide compatibility for existing Psionics characters.
4. **Play UI:** display and operate on generic resources; remove Psionics-only spending assumptions from shared API paths.
5. **Creator schema:** expose resource definitions and progression/recovery configuration to supported content elements.
6. **Psionics migration:** move its current point and scaling-die configuration onto the generic contract.
7. **Verification:** add engine, API, UI, persistence, level-up/down, multiclass, and rest lifecycle tests.

## 11. Acceptance criteria

- A class-defined point pool and a feat-defined point pool use the same lifecycle.
- Resource maximums update correctly with the owning progression.
- Spending enforces both current availability and per-activation limits.
- Short Rest, Long Rest, and manual-only recovery behave as configured.
- Usage survives save/load and resource progression changes.
- Legacy Psionics characters retain their spent usage through migration.
- The Play API contains no Psionics-specific resource-prefix or spend-limit branch.
- A second resource-using system can be added through content configuration without adding a system-specific branch to the engine or Play API.

## 12. Author-defined ability tabs

Content authors can define a stable tab ID, display label, unlock grant, and
catalog selection rules. Active content determines which tabs are visible in
the builder and Play. The builder offers eligible abilities, including
prerequisites, progression tiers and replacement; Play shows acquired
abilities and their controls. Multiple independent tabs can coexist.

An ability can contain descriptive text, an optional existing spell reference,
activation alternatives, augmentation, and generic dice, number trackers or
checkboxes. Scaling dice support arbitrary configured progression, including
d20, and optional expendable pools. Resource names, costs, recovery and die
progression come from content, not system-specific code.

Alternative spell payment and upcasting are a separate downstream PR.

### First implementation slice

The shared resource snapshot now carries an optional `max_per_activation`
(integer) for normal resource rules. Existing class-owned point/dice trackers
derive the same field from their legacy progression, without changing saved
resource IDs. Shared spending validates the limit and available uses.
The Homebrew Creator exposes an optional fixed limit on the pool block.
Progression-driven generic definitions, tab catalogs, migration, and generic
scaling dice controls remain subsequent implementation work within this PR.

### Content-defined catalog implementation

A class, feat, feature, or other active element can declare `data.ability_tabs`
as an array of definitions. Each has a stable `id`, a display `label`,
an optional `resource_id`, optional `resource_tracking` and optional
`order_progression`. The runtime uses the owning manager's class or character
level, never the tab label. Explicit resource IDs allow abilities to reference
the pool from normal resource-cost rules. Without one, the key is
`ability:<owner-element-id>:<tab-id>`.

An element of type `Custom Ability` declares `data.ability.tab` to identify
its catalog, optional category/order/activation, augmentations and Play
controls. A select rule with `type: "Custom Ability"` and `ability_tab: "<id>"`
offers candidates from that catalog in addition to existing supports and
prerequisite checks. Several tabs can coexist. Active grants determine tab
visibility, and only acquired abilities appear in Play.

Example (synthetic, not bundled content):
```json
{
  "data": {
    "ability_tabs": [{
      "id": "techniques",
      "label": "Techniques",
      "resource_id": "focus",
      "resource_tracking": {
        "mode": "points_with_limit",
        "points": {
          "name": "Focus",
          "maximum": [{"level": 1, "value": 3}, {"level": 5, "value": 8}],
          "spend_limit": [{"level": 1, "value": 1}, {"level": 5, "value": 3}],
          "recovery": "short_rest"
        }
      }
    }]
  },
  "rules": [{
    "kind": "select",
    "type": "Custom Ability",
    "name": "Technique",
    "ability_tab": "techniques",
    "number": 1
  }]
}
```

Legacy `gives_psionics`, `data.psionics`, `Psionic Ability` and
`psionics:<class-id>` remain readable. The compatibility tab uses the same
snapshot and Play rendering as new tabs; old saved manual control keys are
retained. The DM extra-add UI is available for unlocked generic ability catalogs, filtered by catalog ID; legacy Psionics retains its old proxy identity.

### Random outcome tables

A custom ability can declare a roll table in `data.ability.play_controls` (or the legacy
`data.psionics.play_controls`). The Homebrew Creator exposes it alongside the dice button,
tracker and checkbox controls. For example:

```json
{
  "id": "effect",
  "kind": "roll_table",
  "label": "Random effect",
  "expression": "1d6",
  "rows": [
    { "min": 1, "max": 3, "result": "A quiet glow." },
    { "min": 4, "max": 6, "result": "A bright flash." }
  ]
}
```

Ranges are inclusive and must cover all possible totals exactly once. Invalid tables show
a validation message and cannot be rolled. The Play tab shows the result and records it in
the existing session roll history; it does not automatically apply effects or consume a pool.
