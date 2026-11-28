import { invoke } from '@tauri-apps/api/core'

export interface Monster {
  id: number
  game_id: number
  name: string
  species: string | null
  size: string | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface MonsterWeakness {
  id: number
  part_name: string
  sever: number | null
  blunt: number | null
  projectile: number | null
  fire: number | null
  water: number | null
  thunder: number | null
  ice: number | null
  dragon: number | null
  stagger_hp: number | null
}

export interface MonsterAilment {
  id: number
  monster_id: number
  ailment: string
  initial: number | null
  increase: number | null
  max: number | null
  decay_step: number | null
  decay_interval: number | null
  duration_sec: number | null
  damage: number | null
  notes: string | null
}

export interface MonsterTool {
  id: number
  monster_id: number
  tool: string
  normal: number | null
  notfound: number | null
  enraged: number | null
  notes: string | null
}

export interface MonsterPartBreak {
  id: number
  monster_id: number
  part: string
  part_hp: number | null
  break_text: string | null
  extract: string | null
}

export interface CharmSkillView {
  skill_id: number
  skill_name: string
  points: number
}

export interface CharmView {
  id: number
  charm_type: string
  charm_table: number | null
  slots: number
  skills: CharmSkillView[]
}

export interface HunterCharmMaterialView {
  craft_kind: string
  item_id: number
  item_name: string
  quantity: number
}

export interface HunterCharmView {
  id: number
  name: string
  charm_level: number
  rarity: number
  previous_id: number | null
  previous_name: string | null
  skill1_name: string | null
  skill1_level: number | null
  skill2_name: string | null
  skill2_level: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  materials: HunterCharmMaterialView[]
}

export interface ComradeWeapon {
  id: number
  name_jp: string
  price: number | null
  rarity: number | null
  attack: number | null
  element: string | null
  sharpness: string | null
  affinity: string | null
  style: string | null
}

export interface ComradeArmor {
  id: number
  name_jp: string
  slot: string
  rarity: number | null
  price: number | null
  defense: number | null
  fire: number | null
  water: number | null
  thunder: number | null
  ice: number | null
  dragon: number | null
  materials_jp: string | null
}

export interface ComradeSkill {
  id: number
  name_jp: string
  memory: string | null
  effect_jp: string | null
  cost: number | null
  learn_level: string | null
}

export interface BuddyWeapon {
  id: number
  kind: string
  name: string
  attack_type: string | null
  attack_melee: number | null
  attack_ranged: number | null
  element_type: string | null
  element_melee: number | null
  element_ranged: number | null
  status_type: string | null
  status_melee: number | null
  status_ranged: number | null
  affinity: number | null
  defense_bonus: number | null
}

export interface BuddyArmor {
  id: number
  kind: string
  name: string
  defense: number | null
  fire: number | null
  water: number | null
  thunder: number | null
  ice: number | null
  dragon: number | null
}

export interface EndemicLife {
  id: number
  game_id: number
  name: string
  kind: string | null
  description: string | null
}

export interface MonsterDrop {
  id: number
  monster_id: number
  item_id: number
  item_name: string
  method: string
  part: string | null
  rank: string | null
  quantity: number
  probability: number | null
  condition: string | null
}

export interface MonsterDetail {
  id: number
  game_id: number
  name: string
  species: string | null
  size: string | null
  description: string | null
  weaknesses: MonsterWeakness[]
  ailments: MonsterAilment[]
  tools: MonsterTool[]
  part_break: MonsterPartBreak[]
  drops: MonsterDrop[]
  armor: Armor[]
  weapons: Weapon[]
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  icon_url_lg: string | null
  language: string
}

export interface Weapon {
  id: number
  game_id: number
  name: string
  weapon_type: string
  rarity: number | null
  attack: number | null
  affinity: number | null
  element_type: string | null
  element_value: number | null
  sharpness: string | null
  slots: string | null
  status_type: string | null
  status_value: number | null
  defense_bonus: number | null
  crafting_cost: number | null
  upgrade_path: string | null
  sort_order: number | null
  is_forgeable: boolean
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface MaterialRef {
  item_id: number
  item_name: string
  quantity: number
}

export interface RampageRef {
  skill_id: number
  skill_name: string
  description: string | null
}

export interface WeaponDetail {
  id: number
  game_id: number
  name: string
  weapon_type: string
  rarity: number | null
  attack: number | null
  affinity: number | null
  element_type: string | null
  element_value: number | null
  sharpness: string | null
  slots: string | null
  skills: string | null
  status_type: string | null
  status_value: number | null
  defense_bonus: number | null
  crafting_cost: number | null
  upgrade_path: string | null
  sort_order: number | null
  description: string | null
  materials: MaterialRef[]
  forge_materials: MaterialRef[]
  upgrade_materials: MaterialRef[]
  is_forgeable: boolean
  rampage: RampageRef[]
  coatings: string[]
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface WeaponDetail {
  id: number
  game_id: number
  name: string
  weapon_type: string
  rarity: number | null
  attack: number | null
  affinity: number | null
  element_type: string | null
  element_value: number | null
  sharpness: string | null
  slots: string | null
  skills: string | null
  status_type: string | null
  status_value: number | null
  defense_bonus: number | null
  crafting_cost: number | null
  upgrade_path: string | null
  sort_order: number | null
  description: string | null
  materials: MaterialRef[]
  forge_materials: MaterialRef[]
  upgrade_materials: MaterialRef[]
  is_forgeable: boolean
  rampage: RampageRef[]
  coatings: string[]
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface ArmorSet {
  id: number
  game_id: number
  name: string
  piece_count: number
  rank: string | null
  rarity: number | null
  language: string
  bonus_skill: string | null
  bonus_required: number | null
  bonus_skill2: string | null
  bonus_required2: number | null
}
export interface ArmorSetDetail {
  id: number
  game_id: number
  name: string
  pieces: Armor[]
  language: string
  bonus_skill: string | null
  bonus_required: number | null
  bonus_skill_id: number | null
  bonus_skill2: string | null
  bonus_required2: number | null
  bonus_skill2_id: number | null
}
export interface Armor {
  id: number
  game_id: number
  name: string
  slot_type: string
  rank: string
  rarity: number | null
  defense_base: number | null
  defense_max: number | null
  resistance_fire: number | null
  resistance_water: number | null
  resistance_thunder: number | null
  resistance_ice: number | null
  resistance_dragon: number | null
  slots: string | null
  skills: string | null
  armor_type: string | null
  set_id: number | null
  gender: string | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface ArmorDetail {
  id: number
  game_id: number
  name: string
  slot_type: string
  rank: string
  rarity: number | null
  defense_base: number | null
  defense_max: number | null
  resistance_fire: number | null
  resistance_water: number | null
  resistance_thunder: number | null
  resistance_ice: number | null
  resistance_dragon: number | null
  slots: string | null
  skills: string | null
  set_id: number | null
  armor_type: string | null
  gender: string | null
  crafting_cost: number | null
  description: string | null
  materials: MaterialRef[]
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
  set_name: string | null
  set_bonus_skill: string | null
  set_bonus_required: number | null
  set_bonus_skill2: string | null
  set_bonus_required2: number | null
}

export interface Quest {
  id: number
  game_id: number
  name: string
  name_original: string | null
  type: string | null
  rank: string | null
  hub: string | null
  category: string | null
  stars: number | null
  objective: string | null
  objective_original: string | null
  location: string | null
  location_original: string | null
  time_limit: number | null
  faints_allowed: number | null
  is_key_quest: boolean
  is_urgent: boolean
  client: string | null
  requirements: string | null
  reward_money: number | null
  contract_fee: number | null
  main_monsters: string | null
  description: string | null
  description_original: string | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  hub_icon_name: string | null
  hub_icon_color: string | null
  hub_icon_url: string | null
  language: string
}

export interface QuestReward {
  id: number
  item_id: number
  item_name: string
  quantity: number
  probability: number | null
  condition: string | null
}

export interface QuestDetail {
  id: number
  game_id: number
  name: string
  name_original: string | null
  type: string | null
  rank: string | null
  hub: string | null
  category: string | null
  stars: number | null
  objective: string | null
  objective_original: string | null
  location: string | null
  location_original: string | null
  time_limit: number | null
  faints_allowed: number | null
  is_key_quest: boolean
  is_urgent: boolean
  description: string | null
  description_original: string | null
  client: string | null
  requirements: string | null
  reward_money: number | null
  contract_fee: number | null
  main_monsters: string | null
  rewards: QuestReward[]
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  hub_icon_name: string | null
  hub_icon_color: string | null
  hub_icon_url: string | null
  language: string
}

export interface Item {
  id: number
  game_id: number
  name: string
  category: string | null
  subcategory: string | null
  rarity: number | null
  sell_price: number | null
  buy_price: number | null
  carry_limit: number | null
  sort_order: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  description: string | null
  language: string
}

export interface ItemSource {
  id: number
  source_type: string
  source_id: number | null
  source_name: string | null
  quantity_min: number | null
  quantity_max: number | null
  probability: number | null
  location: string | null
  rank: string | null
  part: string | null
  condition: string | null
}

export interface CombineRecipe {
  component_item_id: number
  component_name: string
  quantity: number
  result_quantity: number
  combine_type: string
  chance: number | null
}

export interface CombineView {
  result_item_id: number
  result_name: string
  category: string | null
  rarity: number | null
  combine_type: string
  chance: number | null
  components: CombineRecipe[]
}

export interface MelderRecipe {
  id: number
  result_item_id: number
  result_name: string
  research_cost: number
  melding_cost: number
  unlock_condition: string | null
  melder_type: string
}

export interface ItemDetail {
  id: number
  game_id: number
  name: string
  category: string | null
  subcategory: string | null
  rarity: number | null
  sell_price: number | null
  buy_price: number | null
  carry_limit: number | null
  sort_order: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  description: string | null
  sources: ItemSource[]
  recipes: CombineRecipe[]
  melder: MelderRecipe | null
  language: string
}

export interface Skill {
  id: number
  game_id: number
  name: string
  description: string | null
  max_level: number | null
  language: string
}

export interface SkillLevel {
  id: number
  points: number
  ability_name: string
  description: string | null
}

export interface DecoMaterial {
  item_id: number | null
  item_name: string
  quantity: number
}

export interface SkillDecoration {
  id: number
  name: string
  slot_size: number | null
  skill_points: number
  secondary_skill_name: string | null
  secondary_points: number | null
  price: number | null
  rarity: number | null
  materials: DecoMaterial[]
  unlock: string
  acquisition: string
}

export interface Decoration {
  id: number
  game_id: number
  name: string
  skill_id: number | null
  skill_name: string | null
  skill_points: number | null
  secondary_skill_id: number | null
  secondary_skill_name: string | null
  secondary_points: number | null
  slot_size: number | null
  rarity: number | null
  price: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface DecorationDetail {
  id: number
  game_id: number
  name: string
  skill_id: number | null
  skill_name: string | null
  skill_points: number | null
  secondary_skill_id: number | null
  secondary_skill_name: string | null
  secondary_points: number | null
  slot_size: number | null
  rarity: number | null
  price: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
  materials: DecoMaterial[]
  unlock: string
  acquisition: string
}

export interface SkillArmorRef {
  id: number
  name: string
  slot_type: string
  rank: string
  rarity: number | null
  defense_base: number | null
  defense_max: number | null
  slots: string | null
  points: number
}

export interface SkillWeaponRef {
  id: number
  name: string
  weapon_type: string
  rarity: number | null
  attack: number | null
  slots: string | null
  points: number
}

export interface SetBonusRef {
  set_id: number
  set_name: string
  rank: string | null
  bonus_skill: string
  required_pieces: number
}

export interface SkillDetail {
  id: number
  game_id: number
  name: string
  description: string | null
  max_level: number | null
  language: string
  levels: SkillLevel[]
  decorations: SkillDecoration[]
  armors: SkillArmorRef[]
  weapons: SkillWeaponRef[]
  set_bonuses: SetBonusRef[]
}

export interface SearchResult {
  kind: string
  id: number
  name: string
  subtitle: string
  route: string
}

export interface SavedBuild {
  version: number
  id: string
  name: string
  game_id: number
  query: AssQueryInput
  solution: AssSolutionView
}

export type FavoriteKind =
  'monster' | 'weapon' | 'armor' | 'armor_set' | 'quest' | 'item' | 'skill' | 'decoration'

export interface Favorite {
  game_id: number
  kind: FavoriteKind
  id: number
  name: string
  created_at: number
}

export function favoriteRoute(gameRouteId: string, fav: Pick<Favorite, 'kind' | 'id'>): string {
  const base = `/${gameRouteId}`
  switch (fav.kind) {
    case 'monster':
      return `${base}/monsters/${fav.id}`
    case 'weapon':
      return `${base}/weapons/${fav.id}`
    case 'armor':
      return `${base}/armor/${fav.id}`
    case 'armor_set':
      return `${base}/armor/sets/${fav.id}`
    case 'quest':
      return `${base}/quests/${fav.id}`
    case 'item':
      return `${base}/items/${fav.id}`
    case 'skill':
      return `${base}/skills/${fav.id}`
    case 'decoration':
      return `${base}/decorations/${fav.id}`
  }
}

export interface AssSkillReq {
  skill_id: number
  points_required: number
}
export interface AssQueryInput {
  game_id: number
  skills: AssSkillReq[]
  hunter_type: string
  gender: string
  hr: number
  elder_star: number
  weapon_slots: number
  include_piercings: boolean
  allow_bad: boolean
  allow_torso_inc: boolean
  sort_by: string | null
}
export interface AssArmorRef {
  id: number
  name: string
  slot_type: string
  rarity: number | null
  defense_base: number | null
  slots: string | null
  skills: string | null
}
export interface AssDecorationRef {
  id: number
  name: string
  slot_size: number | null
  skill_name: string | null
  skill_points: number | null
  secondary_skill_name: string | null
  secondary_points: number | null
  count: number
}
export interface AssSolutionView {
  armors: AssArmorRef[]
  decorations: AssDecorationRef[]
  extra_skills: string[]
  defense: number
  fire_res: number
  water_res: number
  thunder_res: number
  ice_res: number
  dragon_res: number
  rarity: number
  difficulty: number
  slots_spare: number
  slots_spare_detail: number[]
}

export interface MhwMantle {
  id: number
  game_id: number
  name: string
  tool_type: string
  rarity: number | null
  description: string | null
  effect: string
  duration_sec: number | null
  cooldown_sec: number | null
  cooldown_upgraded_sec: number | null
  slots: string | null
  acquisition: string | null
  upgrade_quest: string | null
  upgrade_effect: string | null
  sort_order: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  icon_name_plus: string | null
  icon_color_plus: string | null
  icon_url_plus: string | null
  language: string
}

export interface PalicoGadget {
  id: number
  game_id: number
  name: string
  gadget_type: string
  tribe: string | null
  description: string | null
  effect: string | null
  acquisition: string | null
  sort_order: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
}

export interface PalicoGadgetLevel {
  id: number
  proficiency: number
  ability_name: string
  description: string | null
  unlock_condition: string | null
}

export interface PalicoGadgetDetail {
  id: number
  game_id: number
  name: string
  gadget_type: string
  tribe: string | null
  description: string | null
  effect: string | null
  acquisition: string | null
  sort_order: number | null
  icon_name: string | null
  icon_color: string | null
  icon_url: string | null
  language: string
  levels: PalicoGadgetLevel[]
}

export const api = {
  getMonsters: (gameId: number) => invoke<Monster[]>('get_monsters', { gameId }),
  getWeapons: (gameId: number) => invoke<Weapon[]>('get_weapons', { gameId }),
  getArmor: (gameId: number) => invoke<Armor[]>('get_armor', { gameId }),
  getArmorSets: (gameId: number) => invoke<ArmorSet[]>('get_armor_sets', { gameId }),
  getArmorSetDetail: (id: number) => invoke<ArmorSetDetail | null>('get_armor_set_detail', { id }),
  getQuests: (gameId: number) => invoke<Quest[]>('get_quests', { gameId }),
  getItems: (gameId: number) => invoke<Item[]>('get_items', { gameId }),
  getSkills: (gameId: number) => invoke<Skill[]>('get_skills', { gameId }),
  getDecorations: (gameId: number) => invoke<Decoration[]>('get_decorations', { gameId }),
  getMonsterDetail: (id: number) => invoke<MonsterDetail | null>('get_monster_detail', { id }),
  getMonsterDedicatedSets: (monsterId: number, rank: string | null) =>
    invoke<ArmorSetDetail[]>('get_monster_dedicated_sets', { monsterId, rank }),
  getWeaponDetail: (id: number) => invoke<WeaponDetail | null>('get_weapon_detail', { id }),
  getArmorDetail: (id: number) => invoke<ArmorDetail | null>('get_armor_detail', { id }),
  getQuestDetail: (id: number) => invoke<QuestDetail | null>('get_quest_detail', { id }),
  getItemDetail: (id: number) => invoke<ItemDetail | null>('get_item_detail', { id }),
  getSkillDetail: (id: number) => invoke<SkillDetail | null>('get_skill_detail', { id }),
  getDecorationDetail: (id: number) =>
    invoke<DecorationDetail | null>('get_decoration_detail', { id }),
  searchArmorSets: (query: AssQueryInput) =>
    invoke<AssSolutionView[]>('search_armor_sets', { query }),
  globalSearch: (gameId: number, query: string) =>
    invoke<SearchResult[]>('global_search', { gameId, query }),
  getCombinations: (gameId: number) => invoke<CombineView[]>('get_combinations', { gameId }),
  getMelderRecipes: (gameId: number) => invoke<MelderRecipe[]>('get_melder_recipes', { gameId }),
  getCharms: (gameId: number, skillId?: number | null, minPoints?: number | null) =>
    invoke<CharmView[]>('get_charms', {
      gameId,
      skillId: skillId ?? null,
      minPoints: minPoints ?? null,
    }),
  getHunterCharms: (gameId: number) => invoke<HunterCharmView[]>('get_hunter_charms', { gameId }),
  getHunterCharmDetail: (gameId: number, id: number) =>
    invoke<HunterCharmView | null>('get_hunter_charm_detail', { gameId, id }),
  getCharmDetail: (gameId: number, id: number) =>
    invoke<CharmView | null>('get_charm_detail', { gameId, id }),
  getComradeWeapons: (gameId: number) => invoke<ComradeWeapon[]>('get_comrade_weapons', { gameId }),
  getComradeArmor: (gameId: number) => invoke<ComradeArmor[]>('get_comrade_armor', { gameId }),
  getComradeSkills: (gameId: number) => invoke<ComradeSkill[]>('get_comrade_skills', { gameId }),
  getBuddyWeapons: (gameId: number, kind?: string | null) =>
    invoke<BuddyWeapon[]>('get_buddy_weapons', { gameId, kind: kind ?? null }),
  getBuddyArmor: (gameId: number, kind?: string | null) =>
    invoke<BuddyArmor[]>('get_buddy_armor', { gameId, kind: kind ?? null }),
  getEndemicLife: (gameId: number) => invoke<EndemicLife[]>('get_endemic_life', { gameId }),
  getMhwMantles: (gameId: number) => invoke<MhwMantle[]>('get_mhw_mantles', { gameId }),
  getMhwMantleDetail: (id: number) => invoke<MhwMantle | null>('get_mhw_mantle_detail', { id }),
  getPalicoGadgets: (gameId: number) => invoke<PalicoGadget[]>('get_palico_gadgets', { gameId }),
  getPalicoGadgetDetail: (id: number) =>
    invoke<PalicoGadgetDetail | null>('get_palico_gadget_detail', { id }),
  listBuilds: (gameId: number | null) => invoke<SavedBuild[]>('list_builds', { gameId }),
  saveBuild: (name: string, gameId: number, query: AssQueryInput, solution: AssSolutionView) =>
    invoke<SavedBuild>('save_build', { name, gameId, query, solution }),
  getBuild: (id: string) => invoke<SavedBuild | null>('get_build', { id }),
  deleteBuild: (id: string) => invoke<boolean>('delete_build', { id }),
  importBuild: (json: string) => invoke<SavedBuild>('import_build', { json }),
  listFavorites: (gameId: number | null) => invoke<Favorite[]>('list_favorites', { gameId }),
  toggleFavorite: (gameId: number, kind: FavoriteKind, id: number, name: string) =>
    invoke<boolean>('toggle_favorite', { gameId, kind, id, name }),
  removeFavorite: (gameId: number, kind: FavoriteKind, id: number) =>
    invoke<boolean>('remove_favorite', { gameId, kind, id }),
}
