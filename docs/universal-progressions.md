# Universal stage progressions

An active content element can define one or more **stage progressions** under
`data.progressions`. These tracks are independent of the character's ordinary
class and character level. A stage can grant any existing feature, along with
normal grant, select, statistic, spell, resource and other supported rules.
There are no built-in campaign-specific progression tracks.

The Homebrew Creator's **Stage progressions** field can define the stages and
reference existing content. Reusable class features are available directly from
New element as well as from inside a class. Use a feature's ordinary rules
editor to define its rewards, then reference that feature from the stage.

## Example

A feature that gives a manual, cumulative two-stage progression:

```json
{
  "id": "ID_EXAMPLE_FEATURE_STUDY",
  "name": "Study",
  "type": "Class Feature",
  "source": "Example",
  "data": {
    "progressions": [
      {
        "id": "study",
        "name": "Study progress",
        "advancement": "manual",
        "cumulative": true,
        "stages": [
          {
            "id": "first",
            "name": "First stage",
            "grants": ["ID_EXAMPLE_FEATURE_FIRST_REWARD"]
          },
          {
            "id": "second",
            "name": "Second stage",
            "rules": [
              { "kind": "stat", "name": "intelligence", "value": "1" }
            ]
          }
        ]
      }
    ]
  }
}
```

Define the referenced reward as an ordinary element in your pack. The owner
has a stage-selection slot in the builder while it is active. Selecting a stage
does not spend XP or increase character level. The first stage is a suggested
default; a player or GM can pick any stage in manual mode.

For automatic advancement, set `advancement` to `character_level` or
`class_level`. Give every stage a strictly increasing integer `threshold` from
1 to 50. For class-level advancement also set `class` to the class name, exactly
as displayed (case-insensitive). Automatic tracks use the highest eligible
stage and revert if the qualifying level decreases. Set `cumulative` to false
to replace earlier rewards instead of keeping them.

An item can own the same track. Its stage grants are active with the item's
normal equipment/attunement rules. Manual choices are persisted per inventory
entry when the item is unequipped and equipped again. Removing the inventory
entry removes its saved stage choice. The item remains the same item rather
than being silently exchanged for a new inventory entry.

## Evolving weapons

A stage may also declare a `weapon` object, for example
`{"damage":"2d8","damage_type":"fire","finesse":true}`.
Optional fields are damage dice, damage type, versatile dice, range, finesse
and light. These override the owning inventory instance's attack calculation,
not the shared catalog definition. Cumulative tracks inherit previous fields;
replacement tracks use base item defaults for fields not specified.

Manual stages can be changed in the Builder or the dedicated **Play → Progressions**
tab, where automatic stages are also shown. Weapon overrides also support an integer
`enhancement` and boolean `two_handed`; the latter frees the off-hand when it becomes
required, without replacing the weapon instance. For an item stage, `armor_bonus`
gives a configurable extra AC modifier while the item is active. Cumulative tracks
inherit the most recent specified modifier rather than stacking the same field.
Active weapon changes are displayed in inventory and affect the attack calculation.
Base catalogue entries remain unchanged. Armor category, attunement restrictions,
and weight remain ordinary item properties, not stage overrides.
