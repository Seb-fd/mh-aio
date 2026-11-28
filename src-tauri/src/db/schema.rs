use rusqlite::{Connection, Result};

pub fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        -- Games table
        CREATE TABLE IF NOT EXISTS games (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            abbreviation TEXT NOT NULL,
            release_year INTEGER,
            platform TEXT
        );

        -- Weapons table
        CREATE TABLE IF NOT EXISTS weapons (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            weapon_type TEXT NOT NULL,
            rarity INTEGER,
            attack INTEGER,
            affinity INTEGER,
            element_type TEXT,
            element_value INTEGER,
            sharpness TEXT,
            slots TEXT,
            skills TEXT,
            status_type TEXT,
            status_value INTEGER,
            defense_bonus INTEGER,
            crafting_cost INTEGER,
            upgrade_path TEXT,
            description TEXT,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Armor table
        CREATE TABLE IF NOT EXISTS armor (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            slot_type TEXT NOT NULL,
            rank TEXT NOT NULL,
            rarity INTEGER,
            defense_base INTEGER,
            defense_max INTEGER,
            resistance_fire INTEGER,
            resistance_water INTEGER,
            resistance_thunder INTEGER,
            resistance_ice INTEGER,
            resistance_dragon INTEGER,
            slots TEXT,
            skills TEXT,
            set_id INTEGER,
            armor_type TEXT,
            gender TEXT DEFAULT 'both',
            crafting_cost INTEGER,
            materials TEXT,
            description TEXT,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Armor sets table
        CREATE TABLE IF NOT EXISTS armor_sets (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            bonus_skill TEXT,
            bonus_required INTEGER,
            language TEXT DEFAULT 'en'
        );

        -- Monsters table
        CREATE TABLE IF NOT EXISTS monsters (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            species TEXT,
            size TEXT,
            breakable_parts TEXT,
            ailments TEXT,
            description TEXT,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            icon_url_lg TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Monster weaknesses table
        CREATE TABLE IF NOT EXISTS monster_weaknesses (
            id INTEGER PRIMARY KEY,
            monster_id INTEGER REFERENCES monsters(id),
            part_name TEXT NOT NULL,
            sever INTEGER,
            blunt INTEGER,
            projectile INTEGER,
            fire INTEGER,
            water INTEGER,
            thunder INTEGER,
            ice INTEGER,
            dragon INTEGER
        );

        -- Monster material drop table
        CREATE TABLE IF NOT EXISTS monster_drops (
            id INTEGER PRIMARY KEY,
            monster_id INTEGER REFERENCES monsters(id),
            item_id INTEGER REFERENCES items(id),
            method TEXT NOT NULL,
            part TEXT,
            rank TEXT,
            quantity INTEGER NOT NULL DEFAULT 1,
            probability REAL,
            condition TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Monster -> associated gear (weapons/armor crafted from its materials)
        CREATE TABLE IF NOT EXISTS monster_equipment (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            monster_id INTEGER REFERENCES monsters(id),
            equipment_kind TEXT NOT NULL,
            equipment_id INTEGER NOT NULL
        );

        -- Monster ailment tolerances (poison/paralysis/sleep/KO)
        CREATE TABLE IF NOT EXISTS monster_ailments (
            id INTEGER PRIMARY KEY,
            monster_id INTEGER REFERENCES monsters(id),
            ailment TEXT NOT NULL,
            initial INTEGER,
            increase INTEGER,
            max INTEGER,
            decay_step INTEGER,
            decay_interval INTEGER,
            duration_sec INTEGER,
            damage INTEGER
        );

        -- Monster trap/tool effectiveness (seconds; 0 = immune; dung/meat 1/0)
        CREATE TABLE IF NOT EXISTS monster_tools (
            id INTEGER PRIMARY KEY,
            monster_id INTEGER REFERENCES monsters(id),
            tool TEXT NOT NULL,
            normal INTEGER,
            notfound INTEGER,
            enraged INTEGER
        );

        -- Monster part-break thresholds (MHR Kiranico part tables; extract
        -- color is the wirebug/wyvern-riding drop color).
        CREATE TABLE IF NOT EXISTS monster_part_break (
            id INTEGER PRIMARY KEY,
            monster_id INTEGER REFERENCES monsters(id),
            part TEXT NOT NULL,
            part_hp INTEGER,
            break_text TEXT,
            extract TEXT
        );

        -- Excavated charms (per-game roll tables; skills in charm_skills)
        CREATE TABLE IF NOT EXISTS charms (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            charm_type TEXT NOT NULL,
            charm_table INTEGER,
            slots INTEGER NOT NULL DEFAULT 0,
            skill_sig TEXT NOT NULL DEFAULT ''
        );

        -- Hunter charms (MHW rank tree I->V + craft materials; skills denormalized
        -- like upstream charm_base.csv; materials in hunter_charm_materials)
        CREATE TABLE IF NOT EXISTS hunter_charms (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            charm_level INTEGER,
            rarity INTEGER,
            previous_id INTEGER REFERENCES hunter_charms(id),
            skill1_name TEXT,
            skill1_level INTEGER,
            skill2_name TEXT,
            skill2_level INTEGER
        );

        CREATE TABLE IF NOT EXISTS hunter_charm_materials (
            charm_id INTEGER REFERENCES hunter_charms(id),
            craft_kind TEXT NOT NULL,
            item_id INTEGER REFERENCES items(id),
            quantity INTEGER NOT NULL DEFAULT 1,
            PRIMARY KEY (charm_id, craft_kind, item_id)
        );

        -- Buddy gear (MHR; EN names from Kiranico; melee/ranged split stats;
        -- no materials or rarity upstream).
        CREATE TABLE IF NOT EXISTS buddy_weapons (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            kind TEXT NOT NULL,
            name TEXT NOT NULL,
            attack_type TEXT,
            attack_melee INTEGER,
            attack_ranged INTEGER,
            element_type TEXT,
            element_melee INTEGER,
            element_ranged INTEGER,
            status_type TEXT,
            status_melee INTEGER,
            status_ranged INTEGER,
            affinity INTEGER,
            defense_bonus INTEGER
        );

        -- Rampage system (MHR; weapon-side upgrades + decos).
        CREATE TABLE IF NOT EXISTS rampage_skills (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            description TEXT
        );

        CREATE TABLE IF NOT EXISTS weapon_rampage (
            weapon_id INTEGER REFERENCES weapons(id),
            skill_id INTEGER REFERENCES rampage_skills(id),
            PRIMARY KEY (weapon_id, skill_id)
        );

        CREATE TABLE IF NOT EXISTS rampage_decorations (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            item_id INTEGER REFERENCES items(id),
            name TEXT NOT NULL,
            grants_skill TEXT,
            slot INTEGER,
            weapon_types TEXT,
            description TEXT
        );

        CREATE TABLE IF NOT EXISTS buddy_armor (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            kind TEXT NOT NULL,
            name TEXT NOT NULL,
            defense INTEGER,
            fire INTEGER,
            water INTEGER,
            thunder INTEGER,
            ice INTEGER,
            dragon INTEGER
        );

        -- Felyne comrade gear (MHP3rd; JP names, no EN source exists)
        CREATE TABLE IF NOT EXISTS comrade_weapons (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name_jp TEXT NOT NULL,
            price INTEGER,
            rarity INTEGER,
            attack INTEGER,
            element TEXT,
            sharpness TEXT,
            affinity TEXT,
            style TEXT
        );

        CREATE TABLE IF NOT EXISTS comrade_armor (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name_jp TEXT NOT NULL,
            slot TEXT NOT NULL,
            rarity INTEGER,
            price INTEGER,
            defense INTEGER,
            fire INTEGER,
            water INTEGER,
            thunder INTEGER,
            ice INTEGER,
            dragon INTEGER,
            materials_jp TEXT
        );

        CREATE TABLE IF NOT EXISTS comrade_skills (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name_jp TEXT NOT NULL,
            memory TEXT,
            effect_jp TEXT,
            cost INTEGER,
            learn_level TEXT
        );

        CREATE TABLE IF NOT EXISTS charm_skills (
            charm_id INTEGER REFERENCES charms(id),
            skill_id INTEGER REFERENCES skills(id),
            points INTEGER NOT NULL,
            PRIMARY KEY (charm_id, skill_id)
        );

        -- Endemic life (Wilds-only; non-monster collectible creatures).
        CREATE TABLE IF NOT EXISTS endemic_life (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            kind TEXT,
            description TEXT
        );

        -- Quests table
        CREATE TABLE IF NOT EXISTS quests (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            name_original TEXT,
            type TEXT,
            rank TEXT,
            hub TEXT,
            stars INTEGER,
            objective TEXT,
            location TEXT,
            time_limit INTEGER,
            faints_allowed INTEGER,
            player_limit INTEGER,
            is_key_quest BOOLEAN DEFAULT FALSE,
            is_urgent BOOLEAN DEFAULT FALSE,
            unlocks TEXT,
            description TEXT,
            client TEXT,
            requirements TEXT,
            reward_money INTEGER,
            contract_fee INTEGER,
            main_monsters TEXT,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            hub_icon_name TEXT,
            hub_icon_color TEXT,
            hub_icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Quest rewards table
        CREATE TABLE IF NOT EXISTS quest_rewards (
            id INTEGER PRIMARY KEY,
            quest_id INTEGER REFERENCES quests(id),
            item_id INTEGER REFERENCES items(id),
            quantity INTEGER,
            probability REAL,
            condition TEXT
        );

        -- Items table
        CREATE TABLE IF NOT EXISTS items (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            category TEXT,
            subcategory TEXT,
            rarity INTEGER,
            sell_price INTEGER,
            buy_price INTEGER,
            description TEXT,
            carry_limit INTEGER,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Elder Melder recipes (MHW/Iceborne melding)
        CREATE TABLE IF NOT EXISTS melder_recipes (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            result_item_id INTEGER REFERENCES items(id),
            research_cost INTEGER,
            melding_cost INTEGER,
            unlock_condition TEXT,
            melder_type TEXT DEFAULT 'normal'
        );

        -- Item sources table
        CREATE TABLE IF NOT EXISTS item_sources (
            id INTEGER PRIMARY KEY,
            item_id INTEGER REFERENCES items(id),
            source_type TEXT,
            source_id INTEGER,
            quantity_min INTEGER,
            quantity_max INTEGER,
            probability REAL,
            location TEXT,
            conditions TEXT
        );

        -- Skills table
        CREATE TABLE IF NOT EXISTS skills (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            description TEXT,
            max_level INTEGER,
            effects TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Decorations table (jewels)
        CREATE TABLE IF NOT EXISTS decorations (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            skill_id INTEGER REFERENCES skills(id),
            skill_level INTEGER,
            skill_points INTEGER,
            secondary_skill_id INTEGER REFERENCES skills(id),
            secondary_points INTEGER,
            slot_size INTEGER,
            rarity INTEGER,
            price INTEGER,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Skill ability levels (points -> activated ability, includes negative thresholds)
        CREATE TABLE IF NOT EXISTS skill_levels (
            id INTEGER PRIMARY KEY,
            skill_id INTEGER REFERENCES skills(id),
            points INTEGER NOT NULL,
            ability_name TEXT NOT NULL,
            description TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Normalized armor <-> skill points (parsed from armor.skills string or structured source)
        CREATE TABLE IF NOT EXISTS armor_skill_points (
            armor_id INTEGER REFERENCES armor(id),
            skill_id INTEGER REFERENCES skills(id),
            points INTEGER NOT NULL,
            PRIMARY KEY (armor_id, skill_id)
        );

        -- Normalized weapon <-> skill points
        CREATE TABLE IF NOT EXISTS weapon_skill_points (
            weapon_id INTEGER REFERENCES weapons(id),
            skill_id INTEGER REFERENCES skills(id),
            points INTEGER NOT NULL,
            PRIMARY KEY (weapon_id, skill_id)
        );

        -- Decoration crafting materials (each jewel -> items)
        CREATE TABLE IF NOT EXISTS decoration_materials (
            decoration_id INTEGER REFERENCES decorations(id),
            item_id INTEGER REFERENCES items(id),
            item_name TEXT NOT NULL,
            quantity INTEGER NOT NULL,
            PRIMARY KEY (decoration_id, item_name)
        );

        -- Weapon crafting materials junction table
        CREATE TABLE IF NOT EXISTS weapon_materials (
            id INTEGER PRIMARY KEY,
            weapon_id INTEGER REFERENCES weapons(id),
            item_id INTEGER REFERENCES items(id),
            quantity INTEGER NOT NULL
        );

        -- Weapon FORGE (direct) / UPGRADE recipes
        CREATE TABLE IF NOT EXISTS weapon_craft (
            id INTEGER PRIMARY KEY,
            weapon_id INTEGER REFERENCES weapons(id),
            craft_kind TEXT NOT NULL,
            item_id INTEGER REFERENCES items(id),
            quantity INTEGER NOT NULL
        );

        -- Armor crafting materials junction table
        CREATE TABLE IF NOT EXISTS armor_materials (
            id INTEGER PRIMARY KEY,
            armor_id INTEGER REFERENCES armor(id),
            item_id INTEGER REFERENCES items(id),
            quantity INTEGER NOT NULL
        );

        -- Item combination recipes
        CREATE TABLE IF NOT EXISTS item_combine (
            id INTEGER PRIMARY KEY,
            result_item_id INTEGER REFERENCES items(id),
            component_item_id INTEGER REFERENCES items(id),
            quantity INTEGER NOT NULL,
            result_quantity INTEGER NOT NULL DEFAULT 1,
            combine_type TEXT DEFAULT 'normal',
            chance INTEGER
        );

        -- Bow coating compatibility (MHW/Iceborne; committed mhw_bow_coatings.json
        -- was previously unseeded). One row per (weapon_id, coating).
        CREATE TABLE IF NOT EXISTS weapon_coatings (
            weapon_id INTEGER REFERENCES weapons(id),
            coating TEXT NOT NULL,
            PRIMARY KEY (weapon_id, coating)
        );

        -- Specialized Tools — Mantles & Boosters (MHW/Iceborne exclusive)
        CREATE TABLE IF NOT EXISTS mhw_mantles (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            tool_type TEXT NOT NULL,
            rarity INTEGER,
            description TEXT,
            effect TEXT NOT NULL,
            duration_sec INTEGER,
            cooldown_sec INTEGER,
            cooldown_upgraded_sec INTEGER,
            slots TEXT,
            acquisition TEXT,
            upgrade_quest TEXT,
            upgrade_effect TEXT,
            sort_order INTEGER,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            icon_name_plus TEXT,
            icon_color_plus TEXT,
            icon_url_plus TEXT,
            language TEXT DEFAULT 'en'
        );

        -- Palico Gadgets + Tailraider/Safari (MHW/Iceborne exclusive)
        CREATE TABLE IF NOT EXISTS palico_gadgets (
            id INTEGER PRIMARY KEY,
            game_id INTEGER REFERENCES games(id),
            name TEXT NOT NULL,
            gadget_type TEXT NOT NULL DEFAULT 'gadget',
            tribe TEXT,
            description TEXT,
            effect TEXT,
            acquisition TEXT,
            sort_order INTEGER,
            icon_name TEXT,
            icon_color TEXT,
            icon_url TEXT,
            language TEXT DEFAULT 'en'
        );

        CREATE TABLE IF NOT EXISTS palico_gadget_levels (
            id INTEGER PRIMARY KEY,
            gadget_id INTEGER REFERENCES palico_gadgets(id),
            proficiency INTEGER NOT NULL,
            ability_name TEXT NOT NULL,
            description TEXT,
            unlock_condition TEXT
        );

        -- Indexes
        CREATE INDEX IF NOT EXISTS idx_weapons_game ON weapons(game_id);
        CREATE INDEX IF NOT EXISTS idx_weapons_type ON weapons(weapon_type);
        CREATE INDEX IF NOT EXISTS idx_armor_game ON armor(game_id);
        CREATE INDEX IF NOT EXISTS idx_armor_slot ON armor(slot_type);
        CREATE INDEX IF NOT EXISTS idx_monsters_game ON monsters(game_id);
        CREATE INDEX IF NOT EXISTS idx_quests_game ON quests(game_id);
        CREATE INDEX IF NOT EXISTS idx_items_game ON items(game_id);
        CREATE INDEX IF NOT EXISTS idx_skills_game ON skills(game_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_mats_weapon ON weapon_materials(weapon_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_mats_item ON weapon_materials(item_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_craft_weapon ON weapon_craft(weapon_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_craft_item ON weapon_craft(item_id);
        CREATE INDEX IF NOT EXISTS idx_armor_mats_armor ON armor_materials(armor_id);
        CREATE INDEX IF NOT EXISTS idx_armor_mats_item ON armor_materials(item_id);
        CREATE INDEX IF NOT EXISTS idx_item_combine_result ON item_combine(result_item_id);
        CREATE INDEX IF NOT EXISTS idx_item_combine_component ON item_combine(component_item_id);
        CREATE INDEX IF NOT EXISTS idx_item_sources_item ON item_sources(item_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_coatings_weapon ON weapon_coatings(weapon_id);
        CREATE INDEX IF NOT EXISTS idx_melder_result ON melder_recipes(result_item_id);
        CREATE INDEX IF NOT EXISTS idx_melder_game ON melder_recipes(game_id);
        CREATE INDEX IF NOT EXISTS idx_quest_rewards_quest ON quest_rewards(quest_id);
        CREATE INDEX IF NOT EXISTS idx_monster_drops_monster ON monster_drops(monster_id);
        CREATE INDEX IF NOT EXISTS idx_monster_drops_item ON monster_drops(item_id);
        CREATE INDEX IF NOT EXISTS idx_monster_ailments_monster ON monster_ailments(monster_id);
        CREATE INDEX IF NOT EXISTS idx_monster_tools_monster ON monster_tools(monster_id);
        CREATE INDEX IF NOT EXISTS idx_monster_part_break_monster ON monster_part_break(monster_id);
        CREATE INDEX IF NOT EXISTS idx_charms_game ON charms(game_id);
        CREATE INDEX IF NOT EXISTS idx_charm_skills_charm ON charm_skills(charm_id);
        CREATE INDEX IF NOT EXISTS idx_charm_skills_skill ON charm_skills(skill_id);
        CREATE INDEX IF NOT EXISTS idx_comrade_weapons_game ON comrade_weapons(game_id);
        CREATE INDEX IF NOT EXISTS idx_comrade_armor_game ON comrade_armor(game_id);
        CREATE INDEX IF NOT EXISTS idx_buddy_weapons_game ON buddy_weapons(game_id);
        CREATE INDEX IF NOT EXISTS idx_buddy_armor_game ON buddy_armor(game_id);
        CREATE INDEX IF NOT EXISTS idx_endemic_life_game ON endemic_life(game_id);
        CREATE INDEX IF NOT EXISTS idx_comrade_skills_game ON comrade_skills(game_id);
        CREATE INDEX IF NOT EXISTS idx_monster_eq_monster ON monster_equipment(monster_id);
        CREATE INDEX IF NOT EXISTS idx_skill_levels_skill ON skill_levels(skill_id);
        CREATE INDEX IF NOT EXISTS idx_skill_levels_points ON skill_levels(points);
        CREATE INDEX IF NOT EXISTS idx_armor_skill_points_skill ON armor_skill_points(skill_id);
        CREATE INDEX IF NOT EXISTS idx_armor_skill_points_armor ON armor_skill_points(armor_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_skill_points_skill ON weapon_skill_points(skill_id);
        CREATE INDEX IF NOT EXISTS idx_weapon_skill_points_weapon ON weapon_skill_points(weapon_id);
        CREATE INDEX IF NOT EXISTS idx_decorations_skill ON decorations(skill_id);
        CREATE INDEX IF NOT EXISTS idx_decorations_game ON decorations(game_id);
        CREATE INDEX IF NOT EXISTS idx_decoration_mats_deco ON decoration_materials(decoration_id);
        CREATE INDEX IF NOT EXISTS idx_decoration_mats_item ON decoration_materials(item_id);
        CREATE INDEX IF NOT EXISTS idx_mhw_mantles_game ON mhw_mantles(game_id);
        CREATE INDEX IF NOT EXISTS idx_mhw_mantles_type ON mhw_mantles(tool_type);
        CREATE INDEX IF NOT EXISTS idx_palico_gadgets_game ON palico_gadgets(game_id);
        CREATE INDEX IF NOT EXISTS idx_palico_gadgets_type ON palico_gadgets(gadget_type);
        CREATE INDEX IF NOT EXISTS idx_palico_levels_gadget ON palico_gadget_levels(gadget_id);

        -- Schema/bookkeeping version
        CREATE TABLE IF NOT EXISTS schema_version (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            version INTEGER NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        -- Applied data patches: targeted backfills (see seed::apply_data_patches).
        -- Unlike a DATA_VERSION bump (full re-seed), each patch runs once and
        -- costs a single PK lookup per boot afterwards.
        CREATE TABLE IF NOT EXISTS data_patches (
            name TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
    ",
    )?;

    apply_migrations(conn)?;
    add_idempotency_constraints(conn)?;

    Ok(())
}

/// Make the seed strictly idempotent WITHOUT the old destructive `clear_game`.
///
/// The junction tables below historically used `id INTEGER PRIMARY KEY` (rowid)
/// with no natural UNIQUE key, so `INSERT OR IGNORE` would append duplicate rows
/// on every re-run. These UNIQUE indexes give `INSERT OR IGNORE` a real conflict
/// target so the seed can (and now does) run on every boot without deleting data.
///
/// NULL-safe natural keys are used where a column may be NULL (SQLite treats
/// NULLs as distinct in a UNIQUE index otherwise).
fn add_idempotency_constraints(conn: &Connection) -> Result<()> {
    // Cross-game content: enforce (game_id, id) uniqueness so two games can never
    // collide on a bare `id` primary key. `id` is already PK, so this is a no-op
    // guard that turns accidental future collisions into hard errors instead of
    // silent cross-game mixups.
    let content_tables = [
        "weapons",
        "armor",
        "armor_sets",
        "monsters",
        "quests",
        "items",
        "skills",
        "decorations",
        "mhw_mantles",
        "palico_gadgets",
        "hunter_charms",
        "endemic_life",
    ];
    for t in content_tables {
        conn.execute(
            &format!("CREATE UNIQUE INDEX IF NOT EXISTS uq_{t}_game_id ON {t}(game_id, id)"),
            [],
        )?;
    }

    // Junction / child tables (regenerated reference data). Composite unique keys.
    //
    // A database shipped before these UNIQUE indexes existed may already hold
    // duplicate rows (the old seed deleted + reinserted without any uniqueness
    // guarantee), so `CREATE UNIQUE INDEX` would fail. Deduplicate first (keep
    // the lowest rowid), then create the index. This is idempotent — after the
    // first pass there are no duplicates left.
    //
    // Warm-boot fast path: the dedupe DELETEs are full-table GROUP BY scans
    // over the largest junction tables. Once the UNIQUE index exists,
    // duplicates are impossible by construction, so the scan is provably a
    // no-op and is skipped (checked via sqlite_master, microseconds).
    let existing: std::collections::HashSet<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index'")?
        .query_map([], |r| r.get(0))?
        .collect::<std::result::Result<_, _>>()?;
    let dedupes = [
        ("uq_monster_equipment", "DELETE FROM monster_equipment WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_equipment GROUP BY game_id, monster_id, equipment_kind, equipment_id);"),
        ("uq_item_combine2", "DELETE FROM item_combine WHERE rowid NOT IN (SELECT MIN(rowid) FROM item_combine GROUP BY result_item_id, component_item_id, combine_type, quantity, result_quantity);"),
        ("uq_weapon_craft", "DELETE FROM weapon_craft WHERE rowid NOT IN (SELECT MIN(rowid) FROM weapon_craft GROUP BY weapon_id, craft_kind, item_id);"),
        ("uq_weapon_materials", "DELETE FROM weapon_materials WHERE rowid NOT IN (SELECT MIN(rowid) FROM weapon_materials GROUP BY weapon_id, item_id);"),
        ("uq_armor_materials", "DELETE FROM armor_materials WHERE rowid NOT IN (SELECT MIN(rowid) FROM armor_materials GROUP BY armor_id, item_id);"),
        ("uq_quest_rewards2", "DELETE FROM quest_rewards WHERE rowid NOT IN (SELECT MIN(rowid) FROM quest_rewards GROUP BY quest_id, item_id, IFNULL(condition, ''), quantity, IFNULL(probability, -1));"),
        ("uq_monster_drops2", "DELETE FROM monster_drops WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_drops GROUP BY monster_id, item_id, method, IFNULL(part, ''), IFNULL(rank, ''), IFNULL(condition, ''), quantity, IFNULL(probability, -1));"),
        ("uq_monster_weaknesses", "DELETE FROM monster_weaknesses WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_weaknesses GROUP BY monster_id, IFNULL(part_name, ''));"),
        ("uq_item_sources", "DELETE FROM item_sources WHERE rowid NOT IN (SELECT MIN(rowid) FROM item_sources GROUP BY item_id, source_type, IFNULL(source_id, -1), IFNULL(quantity_min, -1), IFNULL(quantity_max, -1), IFNULL(probability, -1), IFNULL(location, ''), IFNULL(conditions, ''));"),
        ("uq_melder_recipes", "DELETE FROM melder_recipes WHERE rowid NOT IN (SELECT MIN(rowid) FROM melder_recipes GROUP BY game_id, result_item_id);"),
        ("uq_monster_ailments", "DELETE FROM monster_ailments WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_ailments GROUP BY monster_id, ailment);"),
        ("uq_monster_tools", "DELETE FROM monster_tools WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_tools GROUP BY monster_id, tool);"),
        ("uq_monster_part_break", "DELETE FROM monster_part_break WHERE rowid NOT IN (SELECT MIN(rowid) FROM monster_part_break GROUP BY monster_id, part, IFNULL(part_hp, -1));"),
        ("uq_charms", "DELETE FROM charms WHERE rowid NOT IN (SELECT MIN(rowid) FROM charms GROUP BY game_id, charm_type, IFNULL(charm_table, -1), slots, skill_sig);"),
        ("uq_hunter_charms", "DELETE FROM hunter_charms WHERE rowid NOT IN (SELECT MIN(rowid) FROM hunter_charms GROUP BY game_id, name);"),
        ("uq_comrade_weapons", "DELETE FROM comrade_weapons WHERE rowid NOT IN (SELECT MIN(rowid) FROM comrade_weapons GROUP BY game_id, name_jp);"),
        ("uq_comrade_armor", "DELETE FROM comrade_armor WHERE rowid NOT IN (SELECT MIN(rowid) FROM comrade_armor GROUP BY game_id, name_jp, slot);"),
        ("uq_comrade_skills", "DELETE FROM comrade_skills WHERE rowid NOT IN (SELECT MIN(rowid) FROM comrade_skills GROUP BY game_id, name_jp);"),
        ("uq_buddy_weapons", "DELETE FROM buddy_weapons WHERE rowid NOT IN (SELECT MIN(rowid) FROM buddy_weapons GROUP BY game_id, kind, name);"),
        ("uq_buddy_armor", "DELETE FROM buddy_armor WHERE rowid NOT IN (SELECT MIN(rowid) FROM buddy_armor GROUP BY game_id, kind, name);"),
        ("uq_rampage_skills", "DELETE FROM rampage_skills WHERE rowid NOT IN (SELECT MIN(rowid) FROM rampage_skills GROUP BY game_id, name);"),
    ];
    for (index, sql) in dedupes {
        if !existing.contains(index) {
            conn.execute_batch(sql)?;
        }
    }

    conn.execute_batch("
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_equipment ON monster_equipment(game_id, monster_id, equipment_kind, equipment_id);
        DROP INDEX IF EXISTS uq_item_combine;
        CREATE UNIQUE INDEX IF NOT EXISTS uq_item_combine2 ON item_combine(result_item_id, component_item_id, combine_type, quantity, result_quantity);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_weapon_craft ON weapon_craft(weapon_id, craft_kind, item_id);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_weapon_materials ON weapon_materials(weapon_id, item_id);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_armor_materials ON armor_materials(armor_id, item_id);
        DROP INDEX IF EXISTS uq_quest_rewards;
        CREATE UNIQUE INDEX IF NOT EXISTS uq_quest_rewards2 ON quest_rewards(quest_id, item_id, IFNULL(condition, ''), quantity, IFNULL(probability, -1));
        DROP INDEX IF EXISTS uq_monster_drops;
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_drops2 ON monster_drops(monster_id, item_id, method, IFNULL(part, ''), IFNULL(rank, ''), IFNULL(condition, ''), quantity, IFNULL(probability, -1));
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_weaknesses ON monster_weaknesses(monster_id, IFNULL(part_name, ''));
        CREATE UNIQUE INDEX IF NOT EXISTS uq_item_sources ON item_sources(item_id, source_type, IFNULL(source_id, -1), IFNULL(quantity_min, -1), IFNULL(quantity_max, -1), IFNULL(probability, -1), IFNULL(location, ''), IFNULL(conditions, ''));
        CREATE UNIQUE INDEX IF NOT EXISTS uq_melder_recipes ON melder_recipes(game_id, result_item_id);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_ailments ON monster_ailments(monster_id, ailment);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_tools ON monster_tools(monster_id, tool);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_monster_part_break ON monster_part_break(monster_id, part, IFNULL(part_hp, -1));
        CREATE UNIQUE INDEX IF NOT EXISTS uq_charms ON charms(game_id, charm_type, IFNULL(charm_table, -1), slots, skill_sig);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_hunter_charms ON hunter_charms(game_id, name);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_comrade_weapons ON comrade_weapons(game_id, name_jp);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_comrade_armor ON comrade_armor(game_id, name_jp, slot);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_comrade_skills ON comrade_skills(game_id, name_jp);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_buddy_weapons ON buddy_weapons(game_id, kind, name);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_buddy_armor ON buddy_armor(game_id, kind, name);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_rampage_skills ON rampage_skills(game_id, name);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_rampage_decorations ON rampage_decorations(game_id, name);
        CREATE UNIQUE INDEX IF NOT EXISTS uq_palico_gadget_levels ON palico_gadget_levels(gadget_id, proficiency);
    ")?;

    Ok(())
}

pub fn get_schema_version(conn: &Connection) -> Result<i32> {
    conn.query_row("SELECT version FROM schema_version WHERE id = 1", [], |r| {
        r.get(0)
    })
    .or(Ok(0))
}

fn apply_migrations(conn: &Connection) -> Result<()> {
    // MHW items extended fields (carry_limit/icon) — backfill for DBs created before this patch
    add_column_if_missing(conn, "items", "carry_limit", "INTEGER")?;
    add_column_if_missing(conn, "items", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "items", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "items", "icon_url", "TEXT")?;
    add_column_if_missing(conn, "monsters", "description", "TEXT")?;
    add_column_if_missing(conn, "weapons", "description", "TEXT")?;
    add_column_if_missing(conn, "weapons", "status_type", "TEXT")?;
    add_column_if_missing(conn, "weapons", "status_value", "INTEGER")?;
    add_column_if_missing(conn, "weapons", "defense_bonus", "INTEGER")?;
    add_column_if_missing(conn, "armor", "description", "TEXT")?;
    add_column_if_missing(conn, "armor", "armor_type", "TEXT")?;
    add_column_if_missing(conn, "quests", "description", "TEXT")?;
    add_column_if_missing(conn, "quests", "hub", "TEXT")?;
    add_column_if_missing(conn, "quests", "stars", "INTEGER")?;
    add_column_if_missing(conn, "quests", "client", "TEXT")?;
    add_column_if_missing(conn, "quests", "requirements", "TEXT")?;
    add_column_if_missing(conn, "quests", "reward_money", "INTEGER")?;
    add_column_if_missing(conn, "quests", "contract_fee", "INTEGER")?;
    add_column_if_missing(conn, "quests", "main_monsters", "TEXT")?;
    // Decorations extended columns for jewels with two skills
    add_column_if_missing(conn, "decorations", "skill_points", "INTEGER")?;
    add_column_if_missing(conn, "decorations", "secondary_skill_id", "INTEGER")?;
    add_column_if_missing(conn, "decorations", "secondary_points", "INTEGER")?;
    add_column_if_missing(conn, "decorations", "price", "INTEGER")?;
    // Backfill skill_level -> skill_points for legacy rows
    let _ = conn.execute("UPDATE decorations SET skill_points = skill_level WHERE skill_points IS NULL AND skill_level IS NOT NULL", []);
    add_column_if_missing(conn, "items", "buy_price", "INTEGER")?;
    add_column_if_missing(conn, "armor", "gender", "TEXT")?;
    add_column_if_missing(conn, "quests", "name_original", "TEXT")?;
    add_column_if_missing(conn, "item_combine", "combine_type", "TEXT")?;
    add_column_if_missing(conn, "item_combine", "chance", "INTEGER")?;
    let _ = conn.execute(
        "UPDATE item_combine SET combine_type = 'normal' WHERE combine_type IS NULL",
        [],
    );
    add_column_if_missing(conn, "items", "subcategory", "TEXT")?;
    // In-game armor-forge order within each weapon type (faithful to the game
    // weapon-tree sequence, e.g. MHP3rd starts with the Yukumo branch). Falls
    // back to id when NULL (other games keep their id-based order).
    add_column_if_missing(conn, "weapons", "sort_order", "INTEGER")?;
    add_column_if_missing(conn, "quests", "is_urgent", "BOOLEAN DEFAULT FALSE")?;
    // Preserve original JP for MHP3rd quests (EN shown in location/objective, JP kept for reference)
    add_column_if_missing(conn, "quests", "location_original", "TEXT")?;
    add_column_if_missing(conn, "quests", "objective_original", "TEXT")?;
    add_column_if_missing(conn, "quests", "description_original", "TEXT")?;
    // MHP2G offline weapon/armor icons (per-type/slot) — bundle 100% offline
    add_column_if_missing(conn, "weapons", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "weapons", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "weapons", "icon_url", "TEXT")?;
    add_column_if_missing(conn, "armor", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "armor", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "armor", "icon_url", "TEXT")?;
    // Quest offline icons per type + hub (MHWiki) — bundle 100% offline
    add_column_if_missing(conn, "quests", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "quests", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "quests", "icon_url", "TEXT")?;
    add_column_if_missing(conn, "quests", "hub_icon_name", "TEXT")?;
    add_column_if_missing(conn, "quests", "hub_icon_color", "TEXT")?;
    add_column_if_missing(conn, "quests", "hub_icon_url", "TEXT")?;
    // Decoration offline icons per slot_size — bundle 100% offline
    add_column_if_missing(conn, "decorations", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "decorations", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "decorations", "icon_url", "TEXT")?;
    // Monster offline icons per-monster (MHFU/MHP3) — bundle 100% offline
    add_column_if_missing(conn, "monsters", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "monsters", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "monsters", "icon_url", "TEXT")?;
    // Large monster portrait (256px masters for Rise/Wilds) — lists render the
    // 96px `-sm` variant in icon_url; detail pages use icon_url_lg when set.
    add_column_if_missing(conn, "monsters", "icon_url_lg", "TEXT")?;
    // Item chest order (MHW+Iceborne bolsa del juego) — faithful to in-game item box order
    add_column_if_missing(conn, "items", "sort_order", "INTEGER")?;
    let _ = conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_items_sort ON items(game_id, sort_order)",
        [],
    );
    // Monster sections (MHW+Iceborne): small then large, faithful to in-game hunter notes / wiki sections
    add_column_if_missing(conn, "monsters", "sort_order", "INTEGER")?;
    let _ = conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_monsters_sort ON monsters(game_id, sort_order)",
        [],
    );
    // Plan B — upgraded mantle icon (base without star vs plus with star)
    add_column_if_missing(conn, "mhw_mantles", "icon_url_plus", "TEXT")?;
    add_column_if_missing(conn, "mhw_mantles", "icon_name_plus", "TEXT")?;
    add_column_if_missing(conn, "mhw_mantles", "icon_color_plus", "TEXT")?;
    // MHW quest category (assigned/optional/event/arena/challenge/special/siege) — sub-section inside hub
    add_column_if_missing(conn, "quests", "category", "TEXT")?;
    let _ = conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_quests_category ON quests(category)",
        [],
    );
    // 010-mhw-100 verification follow-up: `monster_drops.probability` was
    // REAL NOT NULL, and `INSERT OR IGNORE` turned NULL rates into SILENT
    // SKIPS (183 MHW rows never landed). NULL now means unknown rate (same
    // convention as quest reward tickets). SQLite cannot ALTER COLUMN, so
    // pre-fix databases are rebuilt (no inbound FKs reference monster_drops;
    // indexes are recreated by the idempotency pass + explicitly below).
    let prob_notnull: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('monster_drops') WHERE name = 'probability' AND [notnull] = 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if prob_notnull > 0 {
        conn.execute_batch(
            "CREATE TABLE monster_drops_new (
                id INTEGER PRIMARY KEY,
                monster_id INTEGER REFERENCES monsters(id),
                item_id INTEGER REFERENCES items(id),
                method TEXT NOT NULL,
                part TEXT,
                rank TEXT,
                quantity INTEGER NOT NULL DEFAULT 1,
                probability REAL,
                condition TEXT,
                language TEXT DEFAULT 'en'
            );
            INSERT OR IGNORE INTO monster_drops_new
                SELECT id, monster_id, item_id, method, part, rank, quantity, probability, condition, language FROM monster_drops;
            DROP TABLE monster_drops;
            ALTER TABLE monster_drops_new RENAME TO monster_drops;
            CREATE INDEX IF NOT EXISTS idx_monster_drops_item ON monster_drops(item_id);",
        )?;
    }
    // MHFU part flinch HP (stagger limit) from basic-parts-duration
    add_column_if_missing(conn, "monster_weaknesses", "stagger_hp", "INTEGER")?;
    // 010-mhw-100: qualitative ailment tolerances (Small/Large/Extreme, Effective)
    // from MHWorldData monster_ailments.csv (numerics stay NULL until Kiranico)
    add_column_if_missing(conn, "monster_ailments", "notes", "TEXT")?;
    // 010-mhw-100: second set bonus (27 MHW sets, e.g. Fatalis Legend) from
    // MHWorldData armorset_bonus_base.csv skill2 columns
    add_column_if_missing(conn, "armor_sets", "bonus_skill2", "TEXT")?;
    add_column_if_missing(conn, "armor_sets", "bonus_required2", "INTEGER")?;
    // 010-mhw-100 Phase B: Kiranico trap diminishing chains (10→8→6→4→2) don't
    // fit normal/notfound/enraged; kept as text alongside the first value
    add_column_if_missing(conn, "monster_tools", "notes", "TEXT")?;
    // 010-mhw-100 Phase B: deco acquisition (Elder Melder RP/MP cost for the 24
    // meldable jewels + per-feystone odds); crafting materials stay empty (none
    // exist upstream - jewels come from the Feystone lottery + Melder)
    add_column_if_missing(conn, "decorations", "acquisition", "TEXT")?;
    // Hunter charm per-skill icons: generated recolors of the user-supplied
    // charm line-art (static/icons/src/charm-base.png); color follows skill1
    // via src-tauri/data/charm_skill_colors.json (see patch_mhw_charm_icons).
    add_column_if_missing(conn, "hunter_charms", "icon_name", "TEXT")?;
    add_column_if_missing(conn, "hunter_charms", "icon_color", "TEXT")?;
    add_column_if_missing(conn, "hunter_charms", "icon_url", "TEXT")?;
    Ok(())
}

fn add_column_if_missing(
    conn: &Connection,
    table: &str,
    column: &str,
    column_type: &str,
) -> Result<()> {
    // Validate identifiers to prevent injection; callers use hardcoded names.
    let is_ident = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    };
    if !is_ident(table) || !is_ident(column) {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "invalid identifier {table}.{column}"
        )));
    }
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM pragma_table_info(?1) WHERE name = ?2",
            rusqlite::params![table, column],
            |r| r.get(0),
        )
        .unwrap_or(false);

    if !exists {
        // Double-quote identifiers to handle reserved words safely.
        let stmt = format!(
            "ALTER TABLE \"{}\" ADD COLUMN \"{}\" {}",
            table.replace('"', "\"\""),
            column.replace('"', "\"\""),
            column_type
        );
        conn.execute(&stmt, [])?;
    }

    Ok(())
}
