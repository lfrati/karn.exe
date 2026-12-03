# Roadmap

This document owns the order of work; GitHub issues own bounded work. How we work is in
[AGENTS.md](../AGENTS.md).

## The aim

The work is the engine. It has two goals and one bar:

1. **Read every card.** The grammar reads the Oracle text of every card in the pinned corpus,
   whether or not the engine runs it yet.
2. **Run most of Magic.** Someone who brings a real game should usually find every card in both
   decks available.
3. **What runs is right.** Every transition the engine implements matches the Comprehensive
   Rules, the Oracle text and the rulings. What it cannot do, it refuses with a reason.

## Where it stands

The [README](../README.md#where-it-stands) carries the current numbers; `make readme-progress`
refreshes them. The queue comes from `scripts/blocker_report.py`
([choosing what comes next](#choosing-what-comes-next)).

The roster is `resources/decks/selected-decks.jsonl`: 2,012 published tournament lists from
1994 to 2026, across eleven constructed formats ([the roster](../resources/decks/README.md)).
Three authored Commander targets are pinned separately in `resources/decks/commander.jsonl`;
they do not change the tournament denominator.

**A deck is the unit, because a deck needs every one of its cards.** The median roster deck
is four cards short, and those cards sit behind hundreds of different blockers, so decks
arrive roughly one per card fixed.

**A card that runs is one the engine compiles.** That is not a proof of correct play. Defects
are fixed as they are found.

## The order of work

This part is written for the agent doing the work. You were given a lane, the review pass or
the whole round. A round is one builder per lane working in parallel, then one review pass.
The record is the commit log and the README counts; nothing else needs writing up.

Integrate and publish ready committed work within 30 minutes, using one grouped make check,
without waiting for newer unfinished work.

### If you are a builder

Work in your lane's worktree (`keywords`, `closers`, `grammar` or `mechanisms`). Make it if it is missing:

```sh
git fetch origin
git worktree add ~/git/karn-wt/<lane> -b <lane> origin/main
cd ~/git/karn-wt/<lane>
```

It builds into its own `target/`, so the first build is cold. Run builds and tests through
`~/git/karn-wt/bin/slot`, which shares the machine between the lanes.

For each target:

1. Take the next target in the lane.
2. Build it in the owner the [architecture map](architecture-map.md) names. Ironsmith
   (`~/git/ironsmith`) shows one way each mechanism can be modelled; look when it saves time.
3. Test it on real cards, with expectations from their Oracle text and the rules.
4. Run the blocker report against the snapshot taken before the change. `newly_admitted` is
   what was gained; `no_longer_admitted` should be empty.
5. Commit on your lane branch: one commit per target, with the cards that now run in its
   message. Validate it with `uv run scripts/rules.py --check`, the rules modules you touched
   and the blocker compare of step 4; run the whole rules binary only for a change to shared
   or wide code, or one that lifts a refusal older tests may assert. The orchestrator
   cherry-picks the lanes' commits, runs the one grouped `make check` and pushes. If you
   work alone, with no orchestrator, rebase on `origin/main`, run `make check` once and push.

A target that has not moved a card after two real attempts is skipped: add a line under the
lane's *Skipped* saying what it needs, and take the next one.

```sh
uv run scripts/blocker_report.py --out .cache/before                       # before a target, about 30 s
uv run scripts/blocker_report.py --out .cache/after --compare .cache/before/admission.jsonl
cat .cache/after/admission-compare.json                                    # newly_admitted, no_longer_admitted
uv run scripts/rules.py --check                                            # a few seconds; must say 0 problems
~/git/karn-wt/bin/slot cargo test --locked -p game --test rules scenarios::<module>::   # builds and tests go through slot
git fetch origin && git rebase origin/main                                 # between targets
~/git/karn-wt/bin/slot make check && git push origin HEAD:main            # only when you work alone
```

A wrong-play defect met on the way is fixed if it is small. Otherwise it gets an issue with a
reproduction, and the work goes on.

The listed targets are starting priorities. After they are done or skipped, carry on from the
blocker report as the lane describes, in small coherent batches, until the user explicitly
stops the builders.

### If you are doing the review pass

Do it once the user stops the builders, from the main checkout after `git pull`, in a session
that wrote none of the round. The round began at the `round-start` tag.

Read `round-start..origin/main` and fix what you find: duplicated mechanisms, patches for one
card, cards that run but play wrong. A card you cannot make right goes back to refused. Then
refresh the README counts (`make readme-progress`), compare speed with `round-start`
([performance](performance-replay.md)) and push. Finish by removing each lane's worktree and
branch: `git worktree remove ~/git/karn-wt/<lane>` and `git branch -d <lane>`.

### If you were given the whole round

You are the orchestrator; the lanes do the building. Close the previous round first if its
review has not landed. Then move the tag to where the round starts (`git tag -f round-start
origin/main`), take the baseline (`uv run scripts/blocker_report.py --out .cache/round-baseline`)
and rewrite *This round* from it. Start one builder per lane as a subagent, each in its own
worktree, and a fifth, `quality`, alongside them. Quality fixes the wrong play the last review
left open, merges duplication, and reads the cards each builder commit newly runs. While the
builders work, integrate what they push, check their newly running cards, and give a lane
its next targets from a fresh report before its list runs out. Keep them working until the
user explicitly stops them, then run the review pass in a fresh session. If you cannot start
subagents, take Lane 1 yourself.

### This round

Closed on 2026-12-03. The builders have stopped; the outstanding lane changes and review
commits are integrated, and the lane worktrees are retired. The notes below record this
round's mechanisms and remaining limits. Final coverage counts are in the README; choose
another round's targets from a fresh blocker report.

The numbers are from the blocker report at `6ca6da8` (round-start, 2026-11-24). They estimate
what a target unlocks. A card can show a second blocker once the first is gone.

#### Lane 1: keywords (worktree `keywords`)

Each keyword is declared once, in `crates/game/src/keyword.rs` and `keyword/declaration.rs`,
and its entry in rule 702 is the specification. A keyword whose rule is one sentence about its
permanent, as flying's is, may need only a row in `SENTENCES`. Unearth, Bestow and Overload
are Lane 4's.

In order, with the cards each alone blocks and the roster decks it completes: Escalate
(Collective Brutality, 3 decks); Soulbond (Silverblade Paladin, 3 decks, with its static
"Selector" subject); Outlast (10 cards, 2 decks); Cumulative Upkeep beyond generic mana (26,
1); the Equip variants still refused (17, 1); For Mirrodin! (10, 1); Spectacle (9, 1). Then by
cards blocked alone: Splice 22, Backup 18, Encore 18, Prototype 15, Awaken 14, Embalm 14 with
Eternalize 11, Unleash 13, Reconfigure 13, Devour 13, Umbra Armor 12, Riot 12, Scavenge 12,
Squad 12, Champion 11, Graft 11, Cipher 11, Blitz 10, Reinforce 10, Jump-Start 9, Emerge 9,
Enlist 9. After these, the report's `keyword:` labels by cards blocked alone. Banding,
Partner, Mutate, Daybound and Nightbound need larger machinery and can wait.

Some tests use today's refusals as examples: `crates/game/tests/engine/admission_blockers.rs`
expects a keyword refusal. When a keyword lands, point them at one that is still refused.

*Skipped:*

- Echo moved to Lane 4: printed fixed mana costs use observed per-player acquisitions and actual upkeep boundaries, including repeated upkeeps; a nonmana echo cost ("Echo—Discard a card.") is paid or declined at the same upkeep trigger; grants and unproved positioned history remain refused.
- Unearth moved to Lane 4: printed unearth returns the card with haste and exiles it at the next end step; a resolved rule exiles the permanent instead of any other departure from the battlefield until it leaves (400.7), and a pronoun for a source the effect returned names the permanent it became (400.7j). Granted unearth (Dregscape Sliver, Sedris) remains refused.
- Cascade moved to Lane 4: printed instances share the retained library scan with Discover, check the resulting spell's mana value and return uncast exiles in a captured random order; grants remain refused.
- Suspend moved to Lane 4: fixed-count printed suspend now has its hand action, exile-counter scope and last-counter cast; variable announcements and grants remain refused.
- Overload moved to Lane 4: printed overload reads the card's text a second time with each "target" changed to "each" (702.96a) and casts that definition for its overload cost, chosen before targets are (601.2b); a copy of an overloaded spell is overloaded (707.10). A changed text the grammar does not read, or one that still targets, is refused; granted overload remains refused.
- Miracle moved to Lane 4: printed mana/X costs pause the first actual draw for an explicit reveal and link their exact hand incarnation and price to a trigger. Visibility spans the original occurrence through resolution; grants, ambiguous same-row prices, unknown positioned first draws and deferred announcement-time disclosure remain refused.
- Bestow moved to Lane 4: printed bestow casts a bestowed Aura spell (a layer-4 effect of the object, copied with a spell), resolves as a creature with an illegal target and becomes a creature, as the same object, once unattached; it ceases to be bestowed at the next state-based check rather than at the instant it is unattached, and one that phases in unattached ceases to be bestowed (702.103g).
- Myriad moved to Lane 4: printed myriad has its controller choose at once the opponents other than the defending player to make a copy for, creates those copies tapped and attacking each its player or a planeswalker they control in one event (508.4), and exiles them at end of combat only if any were made; each instance triggers separately (702.116b). The same per-opponent creation reads "for each opponent, create … tapped and attacking that player" (Adeline, Stampede Surfer), and a token copy can enter tapped and attacking (Flamerush Rider, Loki). Battle Angels of Tyr, Hammers of Moradin and Elturel Survivors stay refused for their other text, and a copy of "the exiled card" (Phantom Steed) for its referent.
- Winning and losing by an effect moved to Lane 4: "you win the game" ends the game at once, every other player losing it (104.1, 104.2b), and "target player loses the game" makes that player lose at once (104.3e), leaving a game that goes on (800.4a); nothing more of a program is done once the game is over. Several players winning at once is refused, and so is a player who controls the resolving spell or ability losing a game that goes on (refused as it happens).
- Phasing moved to Lane 4: a phased-out permanent is kept apart from the battlefield as the same object, its status, counters and history kept (702.26b, d); the phasing keyword phases it out in its controller's untap step and what phased out under a player's control phases in then, at once (502.1, 702.26a); what is attached phases out and in with it (702.26g, h); it is removed from combat (506.4), "for as long as" durations end (702.26f), its damage is removed in cleanup (514.2), it leaves the game with its owner (702.26k), and one phased out under a player who left phases in after that player's next turn would have begun, counted in turn order without extra turns (702.26n). "Phase out until" (610.4), effects that phase a permanent in, abilities that trigger on phasing (603.10b) and "can't phase" prohibitions are refused. A snapshot lists the phased-out permanents; the web client does not draw them yet.

Cumulative upkeep currently supports fixed generic mana only; colored, life and choice-bearing repeated costs remain refused.

Outside the game (400.11): a player's sideboard is cards they own outside the game, created at
the start in `Zone::Outside` (never a zone of the game) and seen by their owner alone, the
revealed companion aside. "A card you own from outside the game" is chosen privately as a card
of a hand is; learn (701.48a) is read as its three instructions. A deck plays its sideboard in
the blocker report and the progress counts when its main deck, commanders or companion can
bring a sideboard card in (`deck_archive.played_cards`). Still refused: a CDA printed on a
sideboard card is not applied there (400.11c); Karn, the Great Creator's "or choose a face-up
artifact card you own in exile"; Wish's "play lands and cast spells from outside the game".

Squad (702.157a) pays a mana squad cost any number of times as the spell is cast (`"squad"` in
game-serve and MGN's `additional`), the count carried onto the permanent, whose rule trigger
makes that many token copies at once. A squad cost that is not mana alone (Ruthless Radrat,
Thrill-Kill Disciple) and several squad instances (702.157b) remain refused.

Day and night (731, 702.145) are a designation of the game (`crate::day_night`): a daybound
permanent makes it day and a nightbound one, with no daybound, night (702.145d, g); the untap
step's second part asks the previous turn's active player's casts (502.2); as it becomes night
or day the daybound or nightbound permanents turn over, a daybound card enters transformed at
night, and nothing else transforms them (702.145b-f). game-serve and MGN report it
(`day_night`). Not yet read: "it becomes day/night" said by other effects (731.1) and triggers
on day becoming night.

A card the effect names ("You may cast that card", "You may cast the copy") is cast as the
effect is applied for its ordinary costs as well as for none (608.2g, 707.12): Chandra, Torch of
Defiance, Kaervek, Nashi, Oskar and Vaan. "You may play the exiled card", "You may play that
card" plays a land as the effect is applied, only in its player's turn and while they may play
a land (305.2a-b, 305.3), and turns a card exiled face down face up first (406.3a); a trailing
condition of the game gates the offer: Djinn of Wishes, Horde of Notions, Fight Rigging,
Cemetery Tampering, Widespread Thieving, Windbrisk Heights, Mosswort Bridge and Clive's
Hideaway. A trailing condition of what the card is ("if it's an instant spell with mana value 2
or less") describes the spell it may be cast as (601.3e), a card exiled face down asked as it
would be face up: Discover the Impossible; one of the players gates the offer: Howltooth
Hollow. "Cast any number of …" offers the cards again after each cast until
its player declines, the rest staying where they are: Chandra Ablaze (from a graveyard),
Izzet Chemister (the cards exiled with it, 607.2a), The Great Synthesis (spells from a hand). Still
refused: a cast after an optional look (Galvanoth) and "during your next turn, you may play
that card" (Galvanic Relay).

"Pay any amount of {E}", "of life" (107.1c): X {E} or X life, X chosen as it is paid, no more
than the {E} held or the life total (107.14, 119.4); "that much" and "paid this way" are what
was paid, nothing when it was declined, and a payment the text requires may be declined as
paying zero (119.4b): Galvanic Discharge, Harnessed Lightning, Die Young, Aether Spike and
Vizkopa Confessor. Still refused: any amount of mana, "one or more {E}", a payment with an X
already (Wrath of the Skies), several players paying (Plague of Vermin), "up to that many
creatures tapped this way" (Suppression Ray) and Necrodominance's skipped draw step.

"Escapes with" (702.138c): an entry replacement that applies when the permanent's spell was cast
with escape, its cast route carried to the entering permanent so it holds as it enters; "if it
escaped" (702.138b) is asked as how the permanent came, beside "if it was cast": Woe Strider,
Ox of Agonas, Phoenix of Ash, Chainweb Aracnir, Underworld Charger, Charred Graverobber,
Underworld Rage-Hound, Voracious Typhon and Loathsome Chimera. Still refused: escaping with an
ability (Skyway Robber) or a choice of counters (Tizerus Charger).

"Play with the top card of your library revealed", "Your opponents play with their hands
revealed" (701.18c, 401.5): a rule in force on the players it is said of, by which every player
sees that hand or top card. A new top card is not revealed until the spell, ability or land
play that changed it is done, and each card drawn of several is revealed as it is drawn:
Courser of Kruphix, Future Sight, Magus of the Future, Goblin Spy, Garruk's Horde, Telepathy,
Seer's Vision, Revelation and Wandering Eye. Not done: a card that stops being revealed and is
revealed again is not made a new object (401.6). Still refused for their other abilities:
Oracle of Mul Daya, Conspicuous Snoop, Melek, Enduring Renewal, Vampire Nocturnus; "the top card
of their libraries" does not parse.

"The Ring tempts you" (701.54): the player gets the emblem named The Ring if they have none and
chooses a creature they control as their Ring-bearer, which stays one while they control it.
The emblem's text is the Ring's abilities up to how many times it has tempted them, read as any
other text ("your Ring-bearer" is a designation the selector reads). With it, a supertype an
effect gives is gained, keeping the others (205.4b), and "can't be blocked by creatures with
greater power" compares with the creature that can't be blocked: Samwise the Stouthearted,
Uruk-hai Berserker, Horses of the Bruinen, Fiery Inscription, Relentless Rohirrim, Bilbo,
Retired Burglar, Witch-king of Angmar, Inherited Envelope, Soothing of Sméagol, Birthday Escape,
Rohirrim Lancer, Sam's Desperate Rescue, Bombadil's Song, Ranger's Firebrand, Now for Wrath, Now
for Ruin!, Enraged Huorn, Claim the Precious, Mirrormere Guardian, Slip On the Ring, Dreadful as
the Storm, Took Reaper, The Black Breath, Gollum, Patient Plotter, Stalwarts of Osgiliath,
Boromir, Warden of the Tower, War of the Last Alliance; Prehistoric Pet, Ant-Man, Elusive
Avenger, Tadeas, Juniper Ascendant; Genju of the Realm, Cacophony Unleashed, Glittering Frost,
Super-Soldier Serum, Origin of Spider-Man, Leyline of Singularity and On Serra's Wings. Not
done: "whenever the Ring tempts you" and "chooses a creature as your Ring-bearer" triggers
(Nazgûl, Sméagol, Helpful Guide, Sauron, the Dark Lord); The Ring Goes South, Ringsight and
Scroll of Isildur stay refused for their other parts.

One replacement of either of two events (614.1a): "If a nontoken creature an opponent owns would
die or a creature card not on the battlefield would be put into an opponent's graveyard, exile
that card instead" replaces a move to a graveyard that either arm describes, a card's zone
("not on the battlefield") read as a description: Anafenza, the Foremost.

A trigger on the status a permanent entered with (110.5b, 603.2): "Whenever a permanent you
control enters tapped", "When this land enters untapped", read from what it was as it entered,
though it untaps since: Amulet of Vigor, Dwarven Mine, Gingerbread Cabin, Idyllic Grange.
"enters attacking" as a trigger stays refused.

#### Lane 2: deck closers (worktree `closers`)

Mechanisms in the program and binding owner (`crates/game/src/program.rs` and `program/`),
each the last thing keeping several roster decks from running. One builder: these all meet in
the same files.

The order is greedy: each card is the one that completes the most roster decks once every
card before it runs (decks completed in brackets). Chain Lightning (6), with Chain of Vapor,
Plasma and Smog; Vendilion Clique (4); True-Name Nemesis (5); Hymn to Tourach (4), with the
49 cards that select at random; Mishra's Bauble (4); Dragon's Rage Channeler (4); Prohibit and
Lead the Stampede (4 each); Urza's Rage and Gideon Jura (3 each). Then Tamiyo, the Moon Sage;
Voice of Resurgence; Cunning Wish; Vedalken Shackles; Blightning; Counterbalance; Chrome Mox;
Threads of Disloyalty; Gempalm Incinerator; Glimpse of Nature; Tasigur, the Golden Fang;
Garruk Relentless; Liliana, the Last Hope; Fires of Invention; Rising Waters; Demonfire; Glint
Hawk Idol; Tribal Flames; Gaddock Teeg; Surgical Extraction; Merrow Reejerey; Urza's Bauble;
Pillar of Flame (2 to 3 each). Chain Lightning and Urza's Rage were skipped last round; their
notes below say what they need, and they still close the most decks. After the list, recompute
the greedy order from a fresh report, or sort `deck-labels.jsonl` by `sole_decks`.

- [#33](https://github.com/lfrati/karn.exe/issues/33): copy exceptions discard a Room's
  halves. This is known wrong play.

The widest labels are many mechanisms under one name: `input reference: nothing before it
supplies the required participant/cardinality` holds 236 cards and `program: control flow not
lowered` 341. Take a family of cards inside one, not the label.

This lane is slower than the keywords: each target is a different mechanism. It is here
because it is what moves the deck count.

*Skipped:*

- Time Vault: direct replacement lowering and ordinary optional-skip composition both stop
  before a resumable proposed turn. [#37](https://github.com/lfrati/karn.exe/issues/37) tracks
  retaining that candidate, competing skips and the follow-up in the next actual turn.

- Oath of Druids: typed chooser/predicate lowering and an actor-owned optional reveal attempt
  still stop at moving the matched creature and the other revealed cards to two destinations.
  [#38](https://github.com/lfrati/karn.exe/issues/38) tracks the retained chooser/result partition;
  incomplete experiments were removed.

- Chain Lightning / Chain of Vapor: two narrowed copy probes still require optional
  copying, an explicit copy controller and one-target retargeting; existing stack-copy
  execution assigns the effect controller. Both complete cards remain refused.
- Leading modifiers (Urza's Rage / Gideon Jura): narrowed damage and attack-requirement
  probes need per-damage prevention scope and next-turn rules requiring a particular
  defender. Neither maps safely to the current global prevention or turn lifetimes.
- Browbeat / Vexing Devil: named-player and any-player damage offers both need a
  resumable optional damage action with per-player outcomes. Object-payment outcomes
  do not represent that choice. Both complete cards remain refused.

#### Lane 3: grammar (worktree `grammar`)

Unread phrasing families, in `crates/grammar` only. 839 roster decks hold an unread card and
581 of them hold exactly one. Reading a card does not make it run: it moves the card into the
other lanes' queues.

Take the family each of these stops in, by decks completed: at "of" (Winding Constrictor,
Cemetery Illuminator; completes 3, held by 15 decks); "monarch" (Azure Fleet Admiral, 2);
"library" (Aven Mindcensor, Gonti); "votes" (Council's Judgment, 2); "," (Pelt Collector, held
by 13); "instead" (Abundance); "until" (Mosswood Dreadknight); "as" (Aluren); "and" (Lunar
Convocation); "or" (Crystal Shard, Turnabout); "/" (Anje, Maid of Dishonor); Ghostfire Blade,
Improvisation Capstone, Master of the Wild Hunt, Twinferno; then "." (held by 24). After
these, take unread roster cards from the report. A card that newly reads must run right or be
refused by the engine; check what the compiler does with each.

The word where reading stops is not the unit of work. One word is the stop of many different
phrases, and a rule written for one card's sentence is a patch. The unit is a **family**: one
way of saying one kind of thing, read wherever it occurs. [The grammar](grammar.md) has the
method and the tool that finds the families. Cards no roster deck names still count toward
the first goal: a family's rule covers them too.

*Skipped:*

- Drain Life: direct capped-gain and scalar-minimum decompositions both stop in the amount
  grammar. Needs receiver-specific ceilings and pre-damage life/loyalty snapshots; a current
  statistic or a sum of recipient limits would change its meaning.

#### Lane 4: mechanisms (worktree `mechanisms`)

Take Bestow (29 cards; Boon Satyr completes 3 decks), Unearth (49 cards, 2 decks), Overload
(18 cards; Counterflux, 2 decks), then Myriad and the grants Cascade, Suspend, Miracle and Echo
still refuse, and Echo's nonmana costs. Then the report's mechanism-shaped labels: delayed
triggers on a relative turn or a recurring step (40 cards), keywords granted by a program
(149), continuous changes to players (38).
Read each mechanism in the pinned Ironsmith checkout before designing it, then build the
missing capability named in the skip notes. The two-attempt skip rule does not apply:
stay with each mechanism until actual Oracle cards run with tested behavior. Publish useful
steps that pass their focused tests, continuing immediately after a structural step while its cards
remain refused. Continue until the user explicitly stops the builders.

*Skipped:*

- Described casts: "you may cast a spell with mana value 3 or less from your hand without
  paying its mana cost", "an instant or sorcery spell from among them" offer one card of the
  controller's hand or graveyard, or of a group the text named in a library, hand or exile,
  and ask the description of the spell as it would be cast: of the half, face or Adventure
  chosen (709.3a, 712.11c, 715.3a), with X 0 for a free spell (107.3b), even of a card in its
  caster's own hand (601.3e). A cast from among graveyard cards, one for ordinary costs by
  mana value, a description comparing or sharing with another object (Reinterpret, Baral and
  Kari Zev, Counterlash), another player's cast and a cast of one of several groups remain
  refused.
- Damage and destruction this way: "a creature dealt damage this way" is a recipient of the
  one instruction of the effect that dealt damage (608.2c), a player as well as an object.
  "If a creature [dealt damage this way] would die this turn, exile it instead" is a
  replacement of any creature it describes, asked as each would die (614.1a, 611.2c). "Can't
  be regenerated [this turn]" leaves regeneration shields unapplied, though they are still
  made (701.19c), and "a creature destroyed this way can't be regenerated" is said of a
  destroy of creatures alone. Soul Rend (a delayed draw after a conditional destroy),
  Essence Vortex ("unless"), damage of several instructions (Skeletonize, Reckless Blaze,
  Ghired's Belligerence) and "can't be regenerated" with no duration (Whippoorwill) remain
  refused.
- "You may [exile, return, put] a card from a graveyard or from exile": whether and which
  are one choice of the controller (608.2d), and "if you do" asks whether they were chosen.
  A card exiled face down that player may not look at is chosen as its pile, the card one
  of that pile at random (406.4); a pile is the cards one instruction exiled face down. "A
  creature card exiled with this creature" is chosen the same way, of the cards its linked
  ability exiled (607.2a). A
  destroy (which may not be done once chosen), counters, a choice of other than a fixed
  number (Oblivion Sower, Specter of Mortality), and one made by another player or by each
  player (Carrion Rats) remain refused, as do a card from a hand and a graveyard together
  (Swift Warkite, Dakkon, Kastral, Dread Tiller).
- "A creature card put into a graveyard this way", "for each land card put into their
  graveyard this way": a card in that graveyard that an instruction of the effect put there,
  as the card it is there (608.2c, 400.7), chosen or counted; "from among the cards milled
  this way" names the mill's group. "If you don't" after "you may put a card from among
  them" asks whether that was done (it read the mill's outcome: Ainok Wayfarer and
  Ostrich-Horse never got their counter). Refused: beside a sacrifice, surveil or counter,
  which keep no result group, and read later by a delayed body (Song of Blood), which would
  count only the cards still there.

#### Quality (worktree `quality`)

Alongside the builders, from the review of the round before: the wrong play it left open
(Aurora Phoenix's "spell with cascade", Deep-Sea Kraken's "it", "while it's exiled" on
Dinosaurs on a Spaceship and Veiling Oddity); the cards it refused to support properly
(Underworld Cerberus, Loaming Shaman, Increasing Confusion, Rally the Righteous); the
duplication it found (Cascade and Discover's scans, name-checked Suspend haste and Warp,
Rampage/Afflict/Bushido, Echo's JSON search), with unchanged programs and blocker report to
show behaviour kept. Then the newly running cards of each builder commit that their builder
did not test.

#### Not this round

The Commander targets, [#34](https://github.com/lfrati/karn.exe/issues/34) (MGN cannot say
which flashback cost was chosen) and [#35](https://github.com/lfrati/karn.exe/issues/35)
(`make progress` reports no attributed rules from its snapshot).

### Choosing what comes next

- For decks, take the blocker that completes the most roster decks. For cards, take the
  blocker that alone keeps the most cards from running. The blocker report gives both.
- Removing one blocker often uncovers the next on the same card. A card counts when it runs.
- A defect in a card that runs outranks new cards.

## Out of scope

- Move search, playing policies and anything that chooses for a player. They are callers of
  the engine and live outside this repository.
- A second recording format. Integration tests are MGN records ([testing](testing.md)).
- Refreshing the pinned rules, cards or decks as a side effect of other work. The corpus is
  dated 2026-10-11 and the rules 2026-09-25; a refresh is its own piece of work.
