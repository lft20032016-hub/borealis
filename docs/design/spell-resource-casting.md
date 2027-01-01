# Spellcasting with configurable resources

Play allows choosing a casting method before casting: a spell slot of its level or a higher level, a Pact Magic slot, an existing free cast or ritual, a manual tracker with prices, or a content-defined resource. Using the selection does not spend anything until Cast is pressed. Normal free cast and concentration behavior remains unchanged.

## Content

Add `data.spell_casting_resources` to an active class, feature, or equipped item. The Homebrew Creator exposes the same fields in General > Spell resource casting. The ID must name an existing active resource pool (a `resource` rule or a custom ability tab's explicit resource ID). Example configuration:

```json
{
  "spell_casting_resources": [
    {
      "resource_id": "focus",
      "costs": { "1": 2, "2": 3, "3": 5 }
    }
  ]
}
```

By default the casting block is the declaring element's name, such as a class or equipped item. An explicit `spellcasting` name targets another block, and an optional `spell_ids` array narrows the spells eligible for that pool. The costs are per casting level (1–9), not per spell level: a level 1 spell may use a configured level 2 price to upcast; a level 2 spell cannot be downcast. Unlisted levels are unavailable. Prices must be positive integers. Resources must exist and have enough uses; the shared per-activation cap applies when configured. The cast command rechecks the spell's readiness, the configured cost and active pool on the server before spending.

Players may also enable casting prices on a manual Play tracker. Manual tracker prices are character-level house rules; the content-defined method is scoped to its casting block. No specific spell-point table or third-party class mechanics is included.

## Independent item charges

When an equipped item's own `resource` rule is referenced by its spellcasting payment
configuration, the engine tracks the charges by inventory instance and authored resource ID.
Two copies of the same item have separate balances and separately labeled casting methods.
The authored ID in a homebrew file does not change. Existing shared saved expenditure is
assigned to the first active copy when migrated; the former shared state cannot identify which
copy was originally used. Legacy resources not used as configured item spellcasting payments
retain their existing IDs.
