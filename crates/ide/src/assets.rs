//! Model and animation names given to the natives that take them
//! (`RequestModel('prop_x')`, `TaskPlayAnim(ped, 'dict', 'clip', ...)`), to the
//! framework helpers that spawn models, compared with `GetEntityModel(e)` and
//! written in table fields named like a model (``{ model = `adder` }``).
//!
//! Only literals at known positions count. A bare `joaat('x')` or `` `x` `` is
//! not a model (weapons, components and sounds are hashed the same way); inside
//! a model position it is.

use crate::selection::token_at;
use crate::workspace::Workspace;
use crate::{Parse, TextRange, TextSize};
use cfx_lua_assets::AssetType;
use cfx_lua_assets::game::{game, joaat};
use cfx_lua_syntax::SyntaxKind::*;
use cfx_lua_syntax::{SyntaxNode, SyntaxToken};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetRole {
    Model,
    Dict,
    Clip,
    /// A weapon, vehicle weapon, gadget, component, ammo type or pickup name.
    Weapon(WeaponKind),
    /// An id or name of the FiveM docs' game references (a control, a blip
    /// sprite, a radio station, ...).
    Ref(RefKind),
}

/// What a game reference names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefKind {
    Control,
    BlipSprite,
    BlipColour,
    Marker,
    Checkpoint,
    HudColour,
    VehicleColour,
    GamerTag,
    ProfileSetting,
    RadioStation,
    Zone,
    KeyMapper,
    /// A key of `RegisterKeyMapping`; the mapper is in `AssetAt::dict`.
    Key,
    /// A `data_file` type of a manifest.
    DataFile,
}

impl RefKind {
    /// Its section of the embedded references (`Key`: `keys:<MAPPER>`).
    pub fn section(self) -> &'static str {
        match self {
            RefKind::Control => "controls",
            RefKind::BlipSprite => "blips",
            RefKind::BlipColour => "blip-colors",
            RefKind::Marker => "markers",
            RefKind::Checkpoint => "checkpoints",
            RefKind::HudColour => "hud-colors",
            RefKind::VehicleColour => "vehicle-colors",
            RefKind::GamerTag => "gamer-tags",
            RefKind::ProfileSetting => "profile-settings",
            RefKind::RadioStation => "radio-stations",
            RefKind::Zone => "zones",
            RefKind::KeyMapper | RefKind::Key => "key-mappers",
            RefKind::DataFile => "data-files",
        }
    }

    /// Written as a number; the others are strings.
    pub fn numeric(self) -> bool {
        !matches!(self, RefKind::RadioStation | RefKind::Zone | RefKind::KeyMapper | RefKind::Key | RefKind::DataFile)
    }

    /// A name its list does not have can be reported (the docs' list of
    /// `data_file` types misses real ones, so those are only hovered).
    pub fn checked(self) -> bool {
        matches!(self, RefKind::RadioStation | RefKind::Zone | RefKind::KeyMapper | RefKind::Key)
    }

    pub fn noun(self) -> &'static str {
        match self {
            RefKind::Control => "control",
            RefKind::BlipSprite => "blip sprite",
            RefKind::BlipColour => "blip colour",
            RefKind::Marker => "marker type",
            RefKind::Checkpoint => "checkpoint type",
            RefKind::HudColour => "HUD colour",
            RefKind::VehicleColour => "vehicle colour",
            RefKind::GamerTag => "gamer tag component",
            RefKind::ProfileSetting => "profile setting",
            RefKind::RadioStation => "radio station",
            RefKind::Zone => "zone",
            RefKind::KeyMapper => "input mapper",
            RefKind::Key => "key",
            RefKind::DataFile => "data file type",
        }
    }

    /// The FiveM docs page.
    pub fn page(self) -> &'static str {
        match self {
            RefKind::Control => "controls",
            RefKind::BlipSprite | RefKind::BlipColour => "blips",
            RefKind::Marker => "markers",
            RefKind::Checkpoint => "checkpoints",
            RefKind::HudColour => "hud-colors",
            RefKind::VehicleColour => "vehicle-references/vehicle-colors",
            RefKind::GamerTag => "gamer-tags",
            RefKind::ProfileSetting => "profile-settings",
            RefKind::RadioStation => "radiostations",
            RefKind::Zone => "zones",
            RefKind::KeyMapper | RefKind::Key => "input-mapper-parameter-ids",
            RefKind::DataFile => "data-files",
        }
    }
}

/// A model, dict or clip name written as a literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetAt {
    pub role: AssetRole,
    /// As written: between the quotes or backticks, or the number.
    pub name: String,
    /// Between the quotes (to the end of an unterminated string), or the number.
    pub content: TextRange,
    /// For a clip: the dict argument of the same call, when it is a literal.
    pub dict: Option<String>,
    /// The lints check it. Not a plain string in a table field (`model = 'iphone'`
    /// may name a phone or a display name) nor a number.
    pub checked: bool,
    /// A number in a model or weapon position, read as a hash.
    pub hash: Option<u32>,
    /// A weapon name written somewhere no call table names (a config, an
    /// inventory item): hovered only, and an item call's hover comes first.
    pub loose: bool,
}

use AssetRole::{Clip, Dict, Model};
use cfx_lua_assets::game::WeaponKind;

const W: AssetRole = AssetRole::Weapon(WeaponKind::Weapon);
const C: AssetRole = AssetRole::Weapon(WeaponKind::Component);
const A: AssetRole = AssetRole::Weapon(WeaponKind::Ammo);
const P: AssetRole = AssetRole::Weapon(WeaponKind::Pickup);
const CONTROL: AssetRole = AssetRole::Ref(RefKind::Control);
const SPRITE: AssetRole = AssetRole::Ref(RefKind::BlipSprite);
const BLIP_COLOUR: AssetRole = AssetRole::Ref(RefKind::BlipColour);
const HUD: AssetRole = AssetRole::Ref(RefKind::HudColour);
const VEH_COLOUR: AssetRole = AssetRole::Ref(RefKind::VehicleColour);
const TAG: AssetRole = AssetRole::Ref(RefKind::GamerTag);
const RADIO: AssetRole = AssetRole::Ref(RefKind::RadioStation);

/// Calls and the arguments (0-based) that name a model, dict or clip.
const CALLS: &[(&str, &[(usize, AssetRole)])] = &[
    // GTA V and CFX natives with a model parameter typed `integer | string` in
    // the native library.
    ("AddDoorToSystem", &[(1, Model)]),
    ("AddModelToCreatorBudget", &[(0, Model)]),
    ("AddScriptToRandomPed", &[(1, Model)]),
    ("CanSetEnterStateForRegisteredEntity", &[(1, Model)]),
    ("CanSetExitStateForRegisteredEntity", &[(1, Model)]),
    ("CreateAmbientPickup", &[(0, P), (6, Model)]),
    ("CreateForcedObject", &[(4, Model)]),
    ("CreateModelHide", &[(4, Model)]),
    ("CreateModelHideExcludingScriptObjects", &[(4, Model)]),
    ("CreateModelSwap", &[(4, Model), (5, Model)]),
    ("CreateMoneyPickups", &[(5, Model)]),
    ("CreateNonNetworkedPortablePickup", &[(0, P), (5, Model)]),
    ("CreateObject", &[(0, Model)]),
    ("CreateObjectNoOffset", &[(0, Model)]),
    ("CreatePed", &[(1, Model)]),
    ("CreatePedInsideVehicle", &[(2, Model)]),
    ("CreatePickup", &[(0, P), (7, Model)]),
    ("CreatePickupRotate", &[(0, P), (11, Model)]),
    ("CreatePortablePickup", &[(0, P), (5, Model)]),
    ("CreateScriptVehicleGenerator", &[(6, Model)]),
    ("CreateVehicle", &[(0, Model)]),
    ("CreateVehicleServerSetter", &[(0, Model)]),
    ("DoesCutsceneEntityExist", &[(1, Model)]),
    ("DoorControl", &[(0, Model)]),
    ("DoorSystemFindExistingDoor", &[(3, Model)]),
    ("GetBoatVehicleModelAgility", &[(0, Model)]),
    ("GetClosestObjectOfType", &[(4, Model)]),
    ("GetClosestVehicle", &[(4, Model)]),
    ("GetCoordsAndRotationOfClosestObjectOfType", &[(4, Model)]),
    ("GetDisplayNameFromVehicleModel", &[(0, Model)]),
    ("GetEntityIndexOfCutsceneEntity", &[(1, Model)]),
    ("GetEntityIndexOfRegisteredEntity", &[(1, Model)]),
    ("GetEntityPickup", &[(1, Model)]),
    ("GetIsVehicleElectric", &[(0, Model)]),
    ("GetMakeNameFromVehicleModel", &[(0, Model)]),
    ("GetModelDimensions", &[(0, Model)]),
    ("GetPedModelHealthConfig", &[(0, Model)]),
    ("GetPedModelPersonality", &[(0, Model)]),
    ("GetRandomVehicleInSphere", &[(4, Model)]),
    ("GetVehicleClassFromName", &[(0, Model)]),
    ("GetVehicleDrivetrainType", &[(0, Model)]),
    ("GetVehicleModelAcceleration", &[(0, Model)]),
    ("GetVehicleModelEstimatedAgility", &[(0, Model)]),
    ("GetVehicleModelEstimatedMaxSpeed", &[(0, Model)]),
    ("GetVehicleModelMaxBraking", &[(0, Model)]),
    ("GetVehicleModelMaxBrakingMaxMods", &[(0, Model)]),
    ("GetVehicleModelMaxKnots", &[(0, Model)]),
    ("GetVehicleModelMaxTraction", &[(0, Model)]),
    ("GetVehicleModelNumberOfSeats", &[(0, Model)]),
    ("GetVehicleModelValue", &[(0, Model)]),
    ("HasClosestObjectOfTypeBeenBroken", &[(4, Model)]),
    ("HasClosestObjectOfTypeBeenCompletelyDestroyed", &[(4, Model)]),
    ("HasCollisionForModelLoaded", &[(0, Model)]),
    ("HasModelLoaded", &[(0, Model)]),
    ("IsEntityTouchingModel", &[(1, Model)]),
    ("IsModelAPed", &[(0, Model)]),
    ("IsModelAVehicle", &[(0, Model)]),
    ("IsModelInCdimage", &[(0, Model)]),
    ("IsModelValid", &[(0, Model)]),
    ("IsNamedRendertargetLinked", &[(0, Model)]),
    ("IsPedInModel", &[(1, Model)]),
    ("IsPedModel", &[(1, Model)]),
    ("IsSpecialAbilityUnlocked", &[(0, Model)]),
    ("IsThisModelABicycle", &[(0, Model)]),
    ("IsThisModelABike", &[(0, Model)]),
    ("IsThisModelABoat", &[(0, Model)]),
    ("IsThisModelACar", &[(0, Model)]),
    ("IsThisModelAHeli", &[(0, Model)]),
    ("IsThisModelAJetski", &[(0, Model)]),
    ("IsThisModelAPlane", &[(0, Model)]),
    ("IsThisModelAQuadbike", &[(0, Model)]),
    ("IsThisModelATrain", &[(0, Model)]),
    ("IsThisModelAnAmphibiousCar", &[(0, Model)]),
    ("IsThisModelAnAmphibiousQuadbike", &[(0, Model)]),
    ("IsVehicleModel", &[(1, Model)]),
    ("LinkNamedRendertarget", &[(0, Model)]),
    ("NetworkAddMapEntityToSynchronisedScene", &[(1, Model)]),
    ("NetworkEarnFromImportExport", &[(1, Model)]),
    ("NetworkSpentPayVehicleInsurancePremium", &[(1, Model)]),
    ("PlaySynchronizedMapEntityAnim", &[(4, Model)]),
    ("PlaystatsPegasaircraft", &[(0, Model)]),
    ("PreloadVehicleAudioBank", &[(0, Model)]),
    ("RegisterEntityForCutscene", &[(3, Model)]),
    ("RegisterObjectScriptBrain", &[(1, Model)]),
    ("RemoveModelFromCreatorBudget", &[(0, Model)]),
    ("RemoveModelHide", &[(4, Model)]),
    ("RemoveModelSwap", &[(4, Model), (5, Model)]),
    ("RequestCollisionForModel", &[(0, Model)]),
    ("RequestMenuPedModel", &[(0, Model)]),
    ("RequestModel", &[(0, Model)]),
    ("ResetPedModelPersonality", &[(0, Model)]),
    ("SetCutscenePedComponentVariation", &[(4, Model)]),
    ("SetCutscenePedComponentVariationFromPed", &[(2, Model)]),
    ("SetCutscenePedPropVariation", &[(4, Model)]),
    ("SetLocalPlayerCanUsePickupsWithThisModel", &[(0, Model)]),
    ("SetMaxNumPortablePickupsCarriedByPlayer", &[(0, Model)]),
    ("SetModelAsNoLongerNeeded", &[(0, Model)]),
    ("SetModelHeadlightConfiguration", &[(0, Model)]),
    ("SetPedModelHealthConfig", &[(0, Model)]),
    ("SetPedModelIsSuppressed", &[(0, Model)]),
    ("SetPedModelPersonality", &[(0, Model)]),
    ("SetPlayerModel", &[(1, Model)]),
    ("SetPlayerParachuteModelOverride", &[(1, Model)]),
    ("SetPlayerParachutePackModelOverride", &[(1, Model)]),
    ("SetPlayerReserveParachuteModelOverride", &[(1, Model)]),
    ("SetTextureVariationOfClosestObjectOfType", &[(4, Model)]),
    ("SetVehicleModelIsSuppressed", &[(0, Model)]),
    ("SetVehicleParachuteModel", &[(1, Model)]),
    ("SpecialAbilityLock", &[(0, Model)]),
    ("SpecialAbilityUnlock", &[(0, Model)]),
    ("TaskVehicleDriveToCoord", &[(7, Model)]),
    ("WouldEntityBeOccluded", &[(0, Model)]),
    // Framework helpers.
    ("lib.requestModel", &[(0, Model)]),
    ("ESX.Game.SpawnObject", &[(0, Model)]),
    ("ESX.Game.SpawnLocalObject", &[(0, Model)]),
    ("ESX.Game.SpawnVehicle", &[(0, Model)]),
    ("ESX.Game.SpawnLocalVehicle", &[(0, Model)]),
    ("ESX.OneSync.SpawnVehicle", &[(0, Model)]),
    ("ESX.OneSync.SpawnObject", &[(0, Model)]),
    ("ESX.OneSync.SpawnPed", &[(0, Model)]),
    ("ESX.OneSync.SpawnPedInVehicle", &[(0, Model)]),
    // `(model, cb, ...)` on the client, `(source, model, ...)` on the server.
    ("QBCore.Functions.SpawnVehicle", &[(0, Model), (1, Model)]),
    ("QBCore.Functions.CreateVehicle", &[(1, Model)]),
    ("QBCore.Functions.CreateAutomobile", &[(1, Model)]),
    ("QBCore.Functions.LoadModel", &[(0, Model)]),
    ("tgiCore.RequestModel", &[(0, Model)]),
    ("tgiCore.spawnVehicle", &[(0, Model)]),
    ("tgiCore.GetVehicleModelStats", &[(0, Model)]),
    // Weapons: natives with a weapon, component, ammo type or pickup hash.
    ("AddAmmoToPed", &[(1, W)]),
    ("AddAmmoToPedByType", &[(1, A)]),
    ("CanUseWeaponOnParachute", &[(0, W)]),
    ("CreateAirDefenceAngledArea", &[(10, W)]),
    ("CreateAirDefenceSphere", &[(7, W)]),
    ("CreateNonNetworkedAmbientPickup", &[(0, P)]),
    ("CreateWeaponObject", &[(0, W)]),
    ("DisableVehicleWeapon", &[(1, W)]),
    ("DoesPickupOfTypeExistInArea", &[(0, P)]),
    ("DoesWeaponTakeWeaponComponent", &[(0, W), (1, C)]),
    ("ExplodePedHead", &[(1, W)]),
    ("ExplodeProjectiles", &[(1, W)]),
    ("GetAmmoInClip", &[(1, W)]),
    ("GetCoordsOfProjectileTypeWithinDistance", &[(1, W)]),
    ("GetMaxAmmo", &[(1, W)]),
    ("GetMaxAmmoByType", &[(1, A)]),
    ("GetMaxAmmoInClip", &[(1, W)]),
    ("GetPedAmmoByType", &[(1, A)]),
    ("GetPedAmmoTypeFromWeapon", &[(1, W)]),
    ("GetPedAmmoTypeFromWeapon_2", &[(1, W)]),
    ("GetPedWeaponLiveryColor", &[(1, W), (2, C)]),
    ("GetPedWeaponTintIndex", &[(1, W)]),
    ("GetPickupHashFromWeapon", &[(0, W)]),
    ("GetProjectileNearPed", &[(1, W)]),
    ("GetTimeOfLastPedWeaponDamage", &[(1, W)]),
    ("GetWeaponAccuracySpread", &[(0, W)]),
    ("GetWeaponClipSize", &[(0, W)]),
    ("GetWeaponComponentAccuracyModifier", &[(0, C)]),
    ("GetWeaponComponentCameraHash", &[(0, C)]),
    ("GetWeaponComponentClipSize", &[(0, C)]),
    ("GetWeaponComponentDamageModifier", &[(0, C)]),
    ("GetWeaponComponentHudStats", &[(0, C)]),
    ("GetWeaponComponentRangeDamageModifier", &[(0, C)]),
    ("GetWeaponComponentRangeModifier", &[(0, C)]),
    ("GetWeaponComponentReticuleHash", &[(0, C)]),
    ("GetWeaponComponentTypeModel", &[(0, C)]),
    ("GetWeaponComponentVariantExtraComponentCount", &[(0, C)]),
    ("GetWeaponComponentVariantExtraComponentModel", &[(0, C)]),
    ("GetWeaponDamage", &[(0, W), (1, C)]),
    ("GetWeaponDamageModifier", &[(0, W)]),
    ("GetWeaponDamageType", &[(0, W)]),
    ("GetWeaponHudStats", &[(0, W)]),
    ("GetWeaponObjectLiveryColor", &[(1, C)]),
    ("GetWeaponRecoilShakeAmplitude", &[(0, W)]),
    ("GetWeaponTimeBetweenShots", &[(0, W)]),
    ("GetWeaponTintCount", &[(0, W)]),
    ("GetWeaponTypeFromPickupType", &[(0, P)]),
    ("GetWeapontypeGroup", &[(0, W)]),
    ("GetWeapontypeModel", &[(0, W)]),
    ("GetWeapontypeSlot", &[(0, W)]),
    ("GiveDelayedWeaponToPed", &[(1, W)]),
    ("GiveWeaponComponentToPed", &[(1, W), (2, C)]),
    ("GiveWeaponToPed", &[(1, W)]),
    ("HasEntityBeenDamagedByWeapon", &[(1, W)]),
    ("HasPedBeenDamagedByWeapon", &[(1, W)]),
    ("HasPedGotWeapon", &[(1, W)]),
    ("HasPedGotWeaponComponent", &[(1, W), (2, C)]),
    ("HasVehicleGotProjectileAttached", &[(2, W)]),
    ("HasWeaponAssetLoaded", &[(0, W)]),
    ("HudSetWeaponWheelTopSlot", &[(0, W)]),
    ("IsPedWeaponComponentActive", &[(1, W), (2, C)]),
    ("IsProjectileTypeInAngledArea", &[(8, W)]),
    ("IsVehicleWeaponDisabled", &[(0, W)]),
    ("IsWeaponValid", &[(0, W)]),
    ("RemoveAllPickupsOfType", &[(0, P)]),
    ("RemoveAllProjectilesOfType", &[(0, W)]),
    ("RemoveWeaponAsset", &[(0, W)]),
    ("RemoveWeaponComponentFromPed", &[(1, W), (2, C)]),
    ("RemoveWeaponFromPed", &[(1, W)]),
    ("RequestWeaponAsset", &[(0, W)]),
    ("SetAmmoInClip", &[(1, W)]),
    ("SetCanPedEquipWeapon", &[(1, W)]),
    ("SetCurrentPedVehicleWeapon", &[(1, W)]),
    ("SetCurrentPedWeapon", &[(1, W)]),
    ("SetPedAmmo", &[(1, W)]),
    ("SetPedAmmoByType", &[(1, A)]),
    ("SetPedDropsInventoryWeapon", &[(1, W)]),
    ("SetPedInfiniteAmmo", &[(2, W)]),
    ("SetPedWeaponLiveryColor", &[(1, W), (2, C)]),
    ("SetPedWeaponTintIndex", &[(1, W)]),
    ("SetWeaponAccuracySpread", &[(0, W)]),
    ("SetWeaponDamageModifier", &[(0, W)]),
    ("SetWeaponExplosionRadiusMultiplier", &[(0, W)]),
    ("SetWeaponObjectLiveryColor", &[(1, C)]),
    ("SetWeaponRecoilShakeAmplitude", &[(0, W)]),
    ("ShootSingleBulletBetweenCoords", &[(8, W)]),
    ("ShootSingleBulletBetweenCoordsIgnoreEntity", &[(8, W)]),
    ("ShootSingleBulletBetweenCoordsIgnoreEntityNew", &[(8, W)]),
    ("ToggleUsePickupsForPlayer", &[(1, P)]),
    ("lib.requestWeaponAsset", &[(0, W)]),
    ("ESX.GetWeapon", &[(0, W)]),
    ("ESX.GetWeaponLabel", &[(0, W)]),
    // The FiveM docs' game references: controls, blips, markers, colours, ...
    ("DisableControlAction", &[(1, CONTROL)]),
    ("EnableControlAction", &[(1, CONTROL)]),
    ("GetControlInstructionalButton", &[(1, CONTROL)]),
    ("GetControlNormal", &[(1, CONTROL)]),
    ("GetControlUnboundNormal", &[(1, CONTROL)]),
    ("GetControlValue", &[(1, CONTROL)]),
    ("GetDisabledControlNormal", &[(1, CONTROL)]),
    ("GetDisabledControlUnboundNormal", &[(1, CONTROL)]),
    ("IsControlEnabled", &[(1, CONTROL)]),
    ("IsControlJustPressed", &[(1, CONTROL)]),
    ("IsControlJustReleased", &[(1, CONTROL)]),
    ("IsControlPressed", &[(1, CONTROL)]),
    ("IsControlReleased", &[(1, CONTROL)]),
    ("IsDisabledControlJustPressed", &[(1, CONTROL)]),
    ("IsDisabledControlJustReleased", &[(1, CONTROL)]),
    ("IsDisabledControlPressed", &[(1, CONTROL)]),
    ("IsDisabledControlReleased", &[(1, CONTROL)]),
    ("SetControlNormal", &[(1, CONTROL)]),
    ("SetInputExclusive", &[(1, CONTROL)]),
    ("SetBlipSprite", &[(1, SPRITE)]),
    ("SetPedAiBlipSprite", &[(1, SPRITE)]),
    ("GetClosestBlipOfType", &[(0, SPRITE)]),
    ("GetFirstBlipInfoId", &[(0, SPRITE)]),
    ("GetNextBlipInfoId", &[(0, SPRITE)]),
    ("SetBlipColour", &[(1, BLIP_COLOUR)]),
    ("SetBlipRouteColour", &[(1, BLIP_COLOUR)]),
    ("SetMainPlayerBlipColour", &[(0, BLIP_COLOUR)]),
    ("SetPedHasAiBlipWithColor", &[(2, BLIP_COLOUR)]),
    ("DrawMarker", &[(0, AssetRole::Ref(RefKind::Marker))]),
    ("DrawMarker_2", &[(0, AssetRole::Ref(RefKind::Marker))]),
    ("CreateCheckpoint", &[(0, AssetRole::Ref(RefKind::Checkpoint))]),
    ("FlashMinimapDisplayWithColor", &[(0, HUD)]),
    ("GetHudColour", &[(0, HUD)]),
    ("ReplaceHudColour", &[(0, HUD), (1, HUD)]),
    ("ReplaceHudColourWithRgba", &[(0, HUD)]),
    ("SetMpGamerTagHealthBarColour", &[(1, HUD)]),
    ("ThefeedSetNextPostBackgroundColor", &[(0, HUD)]),
    ("OverrideMultiplayerChatColour", &[(1, HUD)]),
    ("SetColourOfNextTextComponent", &[(0, HUD)]),
    ("SetFloatingHelpTextStyle", &[(2, HUD)]),
    ("SetHelpMessageTextStyle", &[(1, HUD)]),
    ("SetMinimapComponent", &[(2, HUD)]),
    ("StartGpsCustomRoute", &[(0, HUD)]),
    ("StartGpsMultiRoute", &[(0, HUD)]),
    ("SetVehicleColours", &[(1, VEH_COLOUR), (2, VEH_COLOUR)]),
    ("SetVehicleExtraColours", &[(1, VEH_COLOUR), (2, VEH_COLOUR)]),
    ("SetVehicleDashboardColor", &[(1, VEH_COLOUR)]),
    ("SetVehicleInteriorColor", &[(1, VEH_COLOUR)]),
    ("SetMpGamerTagVisibility", &[(1, TAG)]),
    ("SetMpGamerTagAlpha", &[(1, TAG)]),
    ("SetMpGamerTagColour", &[(1, TAG), (2, HUD)]),
    ("GetProfileSetting", &[(0, AssetRole::Ref(RefKind::ProfileSetting))]),
    ("StatSetProfileSettingValue", &[(0, AssetRole::Ref(RefKind::ProfileSetting))]),
    ("SetVehRadioStation", &[(1, RADIO)]),
    ("SetEmitterRadioStation", &[(1, RADIO)]),
    ("SetRadioToStationName", &[(0, RADIO)]),
    ("ClearCustomRadioTrackList", &[(0, RADIO)]),
    ("ForceMusicTrackList", &[(0, RADIO)]),
    ("FreezeRadioStation", &[(0, RADIO)]),
    ("UnfreezeRadioStation", &[(0, RADIO)]),
    ("IsRadioStationFavourited", &[(0, RADIO)]),
    ("LockRadioStation", &[(0, RADIO)]),
    ("LockRadioStationTrackList", &[(0, RADIO)]),
    ("UnlockRadioStationTrackList", &[(0, RADIO)]),
    ("SetCustomRadioTrackList", &[(0, RADIO)]),
    ("SetInitialPlayerStation", &[(0, RADIO)]),
    ("SetRadioStationIsVisible", &[(0, RADIO)]),
    ("SetRadioStationMusicOnly", &[(0, RADIO)]),
    ("SetRadioTrack", &[(0, RADIO)]),
    ("SetRadioTrackMix", &[(0, RADIO)]),
    ("GetCurrentRadioTrackPlaybackTime", &[(0, RADIO)]),
    ("GetCurrentTrackSoundName", &[(0, RADIO)]),
    ("RegisterKeyMapping", &[(2, AssetRole::Ref(RefKind::KeyMapper)), (3, AssetRole::Ref(RefKind::Key))]),
    ("data_file", &[(0, AssetRole::Ref(RefKind::DataFile))]),
    // Animations.
    ("RequestAnimDict", &[(0, Dict)]),
    ("HasAnimDictLoaded", &[(0, Dict)]),
    ("RemoveAnimDict", &[(0, Dict)]),
    ("DoesAnimDictExist", &[(0, Dict)]),
    ("lib.requestAnimDict", &[(0, Dict)]),
    ("GetAnimDuration", &[(0, Dict), (1, Clip)]),
    ("FindAnimEventPhase", &[(0, Dict), (1, Clip)]),
    ("TaskPlayAnim", &[(1, Dict), (2, Clip)]),
    ("TaskPlayAnimAdvanced", &[(1, Dict), (2, Clip)]),
    ("IsEntityPlayingAnim", &[(1, Dict), (2, Clip)]),
    ("StopAnimTask", &[(1, Dict), (2, Clip)]),
    ("GetEntityAnimCurrentTime", &[(1, Dict), (2, Clip)]),
    ("SetEntityAnimCurrentTime", &[(1, Dict), (2, Clip)]),
    ("GetEntityAnimTotalTime", &[(1, Dict), (2, Clip)]),
    ("PlayEntityAnim", &[(1, Clip), (2, Dict)]),
    ("StopEntityAnim", &[(1, Clip), (2, Dict)]),
    ("TaskSynchronizedScene", &[(2, Dict), (3, Clip)]),
    ("PlaySynchronizedEntityAnim", &[(2, Clip), (3, Dict)]),
];

/// Natives that ask whether an entity is a model or whether a model exists:
/// correct code even when the model is not on the server (an optional addon),
/// so completed and hovered, not checked. So is a `GetEntityModel` comparison.
const ASKING: &[&str] = &[
    "IsVehicleModel",
    "IsPedModel",
    "IsPedInModel",
    "IsEntityTouchingModel",
    "IsModelValid",
    "IsModelInCdimage",
    "HasPedGotWeapon",
    "HasPedGotWeaponComponent",
    "IsPedWeaponComponentActive",
    "DoesWeaponTakeWeaponComponent",
    "HasEntityBeenDamagedByWeapon",
    "HasPedBeenDamagedByWeapon",
    "HasVehicleGotProjectileAttached",
    "HasWeaponAssetLoaded",
    "IsWeaponValid",
    "IsVehicleWeaponDisabled",
    "CanUseWeaponOnParachute",
    "DoesPickupOfTypeExistInArea",
];

/// ESX player methods that take a weapon name first (`xPlayer.addWeapon('WEAPON_PISTOL', 50)`).
const ESX_WEAPON_METHODS: &[&str] = &[
    "addWeapon",
    "removeWeapon",
    "hasWeapon",
    "getWeapon",
    "addWeaponAmmo",
    "removeWeaponAmmo",
    "updateWeaponAmmo",
    "setWeaponTint",
    "getWeaponTint",
    "addWeaponComponent",
    "removeWeaponComponent",
    "hasWeaponComponent",
];

/// Calls whose result compared with a hash is a weapon (`GetSelectedPedWeapon(ped) == `WEAPON_UNARMED``).
const WEAPON_GETTERS: &[&str] = &["GetSelectedPedWeapon", "GetPedCauseOfDeath"];

/// Calls that hash their string: a model when they are in a model position.
const HASHERS: &[&str] = &["joaat", "GetHashKey"];

/// Table fields whose value is a model: `model` and `...Model` (any case),
/// `vehicle`, `prop`, `ped`, `object`.
fn model_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    k.ends_with("model") || matches!(k.as_str(), "vehicle" | "prop" | "ped" | "object")
}

/// How a name is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// `'adder'`
    Plain,
    /// `` `adder` ``, `joaat('adder')`
    Hashed,
    /// `0x...`, `-1234`
    Number,
}

/// The text of a short string or a backtick hash and the range between its
/// quotes, with whether it is closed.
fn string_content(t: &SyntaxToken) -> Option<(TextRange, bool)> {
    let s = t.text();
    let quote = s.chars().next().filter(|q| matches!(q, '\'' | '"' | '`'))?;
    let r = t.text_range();
    let closed = s.len() >= 2 && s.ends_with(quote);
    let end = if closed { r.end() - TextSize::from(1) } else { r.end() };
    Some((TextRange::new(r.start() + TextSize::from(1), end), closed))
}

/// A number literal as a hash: decimal (negative ones wrap) or hex.
/// A whole number written in decimal or `0x` hex: the id a reference
/// position takes. Floats and negative numbers are `None`.
pub fn number_value(s: &str) -> Option<u64> {
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok()).flatten(),
    }
}

fn number_hash(s: &str) -> Option<u32> {
    let (neg, digits) = match s.strip_prefix('-') {
        Some(d) => (true, d.trim_start()),
        None => (false, s),
    };
    let v = match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
        Some(hex) => i64::from_str_radix(hex, 16).ok()?,
        None => digits.parse::<i64>().ok()?,
    };
    let v = if neg { -v } else { v };
    (i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v).then_some(v as u32)
}

/// The call an argument node belongs to, its callee text and its position.
fn call_of<'a>(arg: &SyntaxNode, text: &'a str) -> Option<(SyntaxNode, &'a str, usize)> {
    let args = arg.parent().filter(|p| p.kind() == ARG_LIST)?;
    let index = args.children().position(|c| &c == arg)?;
    let call = args.parent().filter(|c| c.kind() == CALL_EXPR)?;
    let callee = call.first_child().filter(|c| matches!(c.kind(), NAME_EXPR | INDEX_EXPR))?;
    Some((call, &text[callee.text_range()], index))
}

fn roles(callee: &str) -> Option<&'static [(usize, AssetRole)]> {
    if let Some((_, r)) = CALLS.iter().find(|(n, _)| *n == callee) {
        return Some(r);
    }
    // `xPlayer.addWeapon(...)`: any local or field holding an ESX player.
    let (_, method) = callee.rsplit_once('.')?;
    ESX_WEAPON_METHODS.contains(&method).then_some(&[(0, W)])
}

/// A string anywhere that is the game's weapon, component, ammo or pickup name.
fn loose_weapon(t: &SyntaxToken, text: &str) -> Option<AssetAt> {
    let (content, _) = string_content(t).filter(|_| matches!(t.kind(), STRING | HASH_STRING))?;
    let name = &text[content];
    let kind = WeaponKind::of(name)?;
    game().weapon(name)?;
    Some(AssetAt {
        role: AssetRole::Weapon(kind),
        name: name.to_string(),
        content,
        dict: None,
        checked: false,
        hash: None,
        loose: true,
    })
}

/// What the token `t` (a string, backtick hash or number) names, if it is such
/// a literal.
fn classify(t: &SyntaxToken, text: &str) -> Option<AssetAt> {
    placed(t, text).or_else(|| loose_weapon(t, text))
}

/// What a literal in a known position (a call table's argument, a model field,
/// a comparison) names.
fn placed(t: &SyntaxToken, text: &str) -> Option<AssetAt> {
    let (mut content, mut form) = match t.kind() {
        STRING => (string_content(t)?.0, Form::Plain),
        HASH_STRING => (string_content(t)?.0, Form::Hashed),
        NUMBER => (t.text_range(), Form::Number),
        _ => return None,
    };
    let parent = t.parent()?;
    // `data_file 'X'`: a string call argument is the argument list's token.
    let (mut expr, mut at_call) = if parent.kind() == ARG_LIST {
        let call = parent.parent().filter(|c| c.kind() == CALL_EXPR)?;
        let callee = call.first_child().filter(|c| matches!(c.kind(), NAME_EXPR | INDEX_EXPR))?;
        let at = Some((call.clone(), &text[callee.text_range()], 0));
        (parent, at)
    } else {
        let expr = Some(parent).filter(|p| p.kind() == LITERAL_EXPR)?;
        let at = call_of(&expr, text);
        (expr, at)
    };
    if form == Form::Plain
        && let Some((call, callee, index)) = &at_call
        && HASHERS.contains(callee)
    {
        if *index != 0 {
            return None;
        }
        expr = call.clone();
        at_call = call_of(&expr, text);
        form = Form::Hashed;
    }
    if form == Form::Number
        && let Some(minus) =
            expr.parent().filter(|p| p.kind() == UNARY_EXPR && p.first_token().is_some_and(|o| o.kind() == MINUS))
    {
        content = minus.text_range();
        expr = minus;
        at_call = call_of(&expr, text);
    }
    let hash = match form {
        Form::Number => Some(number_hash(&text[content])?),
        _ => None,
    };
    let at = |role, dict, checked| {
        Some(AssetAt { role, name: text[content].to_string(), content, dict, checked, hash, loose: false })
    };
    if let Some((call, callee, index)) = at_call {
        let table = roles(callee)?;
        let role = table.iter().find(|(i, _)| *i == index).map(|(_, r)| *r)?;
        let literal_of = |role: AssetRole| {
            let at = table.iter().find(|(_, r)| *r == role).map(|(i, _)| *i)?;
            let args = call.children().find(|c| c.kind() == ARG_LIST)?;
            let arg = args.children().nth(at).filter(|a| a.kind() == LITERAL_EXPR)?;
            let tok = arg.first_token().filter(|t| t.kind() == STRING)?;
            let (r, closed) = string_content(&tok)?;
            closed.then(|| text[r].to_string())
        };
        if let AssetRole::Ref(kind) = role {
            // An id is a number, a name a string; a number is no hash here.
            if kind.numeric() != (form == Form::Number) || (!kind.numeric() && form != Form::Plain) {
                return None;
            }
            let mapper = if kind == RefKind::Key { literal_of(AssetRole::Ref(RefKind::KeyMapper)) } else { None };
            let name = text[content].to_string();
            return Some(AssetAt {
                role,
                name,
                content,
                dict: mapper,
                checked: kind.checked(),
                hash: None,
                loose: false,
            });
        }
        if form != Form::Plain && !matches!(role, Model | AssetRole::Weapon(_)) {
            return None;
        }
        let dict = if role == Clip { literal_of(Dict) } else { None };
        return at(role, dict, form != Form::Number && !ASKING.contains(&callee));
    }
    let parent = expr.parent()?;
    match parent.kind() {
        // ``GetEntityModel(e) == `adder` ``: asks, so not checked; a plain string
        // there is never equal, so it is not taken for a model. A zone name
        // compared with `GetNameOfZone(...)` is checked.
        BINARY_EXPR => {
            parent.children_with_tokens().filter_map(|e| e.into_token()).find(|o| matches!(o.kind(), EQ2 | NEQ))?;
            let other = parent.children().find(|c| *c != expr)?;
            let callee = other.first_child().filter(|c| other.kind() == CALL_EXPR && c.kind() == NAME_EXPR)?;
            match (&text[callee.text_range()], form) {
                ("GetNameOfZone", Form::Plain) => {
                    let name = text[content].to_string();
                    let role = AssetRole::Ref(RefKind::Zone);
                    Some(AssetAt { role, name, content, dict: None, checked: true, hash: None, loose: false })
                }
                (_, Form::Plain) => None,
                ("GetEntityModel", _) => at(Model, None, false),
                (getter, _) if WEAPON_GETTERS.contains(&getter) => at(W, None, false),
                _ => None,
            }
        }
        FIELD_NAMED => {
            let key = parent.first_token().filter(|k| k.kind() == NAME)?;
            // `sprite = 280` in a blip config: hovered as a blip sprite.
            if key.text().eq_ignore_ascii_case("sprite") && form == Form::Number {
                let name = text[content].to_string();
                return Some(AssetAt {
                    role: SPRITE,
                    name,
                    content,
                    dict: None,
                    checked: false,
                    hash: None,
                    loose: false,
                });
            }
            model_key(key.text()).then_some(())?;
            at(Model, None, form == Form::Hashed)
        }
        _ => None,
    }
}

/// The model, dict or clip name being typed or pointed at.
pub fn asset_at(parse: &Parse, text: &str, offset: TextSize) -> Option<AssetAt> {
    let root = parse.syntax();
    let at = token_at(&root, offset);
    // A number has no quote: its first digit is in it (`5` is hovered there).
    let t = [at.clone().right_biased(), at.left_biased()].into_iter().flatten().find(|t| {
        let start = t.text_range().start();
        matches!(t.kind(), STRING | HASH_STRING | NUMBER)
            && (start < offset || (start == offset && t.kind() == NUMBER))
            && offset <= t.text_range().end()
    })?;
    let a = classify(&t, text)?;
    (offset <= a.content.end()).then_some(a)
}

/// An empty argument of a call that takes a numeric game reference
/// (`SetBlipSprite(blip, |)`): offered for completion before a number is typed.
pub fn reference_slot_at(parse: &Parse, text: &str, offset: TextSize) -> Option<AssetAt> {
    let root = parse.syntax();
    let mut t = token_at(&root, offset).left_biased()?;
    while t.kind() == WHITESPACE {
        t = t.prev_token()?;
    }
    if !matches!(t.kind(), L_PAREN | COMMA) || t.text_range().end() > offset {
        return None;
    }
    let args = t.parent().filter(|p| p.kind() == ARG_LIST)?;
    let index = args.children_with_tokens().filter(|e| e.kind() == COMMA && e.text_range().end() <= offset).count();
    if args.children().any(|c| c.text_range().start() >= t.text_range().end() && c.text_range().start() <= offset) {
        return None;
    }
    let call = args.parent().filter(|c| c.kind() == CALL_EXPR)?;
    let callee = call.first_child().filter(|c| matches!(c.kind(), NAME_EXPR | INDEX_EXPR))?;
    let (_, role) = roles(&text[callee.text_range()])?.iter().find(|(i, _)| *i == index)?;
    let AssetRole::Ref(kind) = role else { return None };
    kind.numeric().then(|| AssetAt {
        role: *role,
        name: String::new(),
        content: TextRange::empty(offset),
        dict: None,
        checked: false,
        hash: None,
        loose: false,
    })
}

/// A `~...~` text formatting code inside a string (`~INPUT_CONTEXT~`, `~r~`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatCode {
    /// Between the tildes, to the cursor when the code is not closed yet.
    pub content: TextRange,
    pub code: String,
    pub closed: bool,
}

/// The formatting code under the cursor: tildes pair up from the start of
/// the string.
pub fn format_code_at(parse: &Parse, text: &str, offset: TextSize) -> Option<FormatCode> {
    let root = parse.syntax();
    let at = token_at(&root, offset);
    let t = [at.clone().left_biased(), at.right_biased()]
        .into_iter()
        .flatten()
        .find(|t| t.kind() == STRING && t.text_range().start() < offset && offset <= t.text_range().end())?;
    let (content, _) = string_content(&t)?;
    let start = usize::from(content.start());
    let cursor = usize::from(offset);
    let body = &text[start..usize::from(content.end())];
    let tildes: Vec<usize> = body.match_indices('~').map(|(i, _)| start + i).collect();
    for pair in tildes.chunks(2) {
        let open = pair[0];
        let close = pair.get(1).copied();
        let end = close.unwrap_or(cursor);
        if open < cursor && cursor <= end {
            let code = &text[open + 1..end];
            if !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'*') {
                return None;
            }
            let range = TextRange::new(TextSize::from(open as u32 + 1), TextSize::from(end as u32));
            return Some(FormatCode { content: range, code: code.to_string(), closed: close.is_some() });
        }
    }
    None
}

/// Every closed model, dict and clip name a file writes in those positions.
pub fn asset_args(parse: &Parse, text: &str) -> Vec<AssetAt> {
    parse
        .syntax()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| match t.kind() {
            STRING | HASH_STRING => string_content(t).is_some_and(|(_, closed)| closed),
            NUMBER => true,
            _ => false,
        })
        .filter_map(|t| classify(&t, text))
        .collect()
}

/// Game models and the workspace's streamed models whose hash is `hash`.
pub fn models_by_hash(ws: &Workspace, hash: u32) -> Vec<String> {
    static GAME: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    let by_hash = GAME.get_or_init(|| game().models().map(|m| (joaat(m), m)).collect());
    let mut out: Vec<String> = by_hash.get(&hash).map(|m| m.to_string()).into_iter().collect();
    for (n, _) in ws.stream_names(false) {
        if joaat(n) == hash && !out.iter().any(|o| o == n) {
            out.push(n.to_string());
        }
    }
    out
}

/// A dict's clips, as far as they could be read.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipList {
    /// Lower-case names with their length in seconds.
    pub clips: Vec<(String, Option<f32>)>,
    /// Every clip has a name here, so a name not in the list is not in the dict.
    pub complete: bool,
    /// Read from the workspace's stream files (which replace the game's dict of
    /// the same name), not from the game's list.
    pub stream: bool,
}

impl ClipList {
    pub fn seconds(&self, clip: &str) -> Option<Option<f32>> {
        let clip = clip.to_ascii_lowercase();
        self.clips.iter().find(|(n, _)| *n == clip).map(|(_, s)| *s)
    }
}

type ReadClips = Option<Arc<(Vec<(String, Option<f32>)>, bool)>>;

/// The clips of one `.ycd`, cached by path, size and modification time;
/// `None` when it cannot be read (escrow, damaged, another layout).
fn stream_clips(path: &Path) -> ReadClips {
    type Cache = HashMap<PathBuf, (u64, Option<SystemTime>, ReadClips)>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let meta = std::fs::metadata(path).ok()?;
    let stamp = (meta.len(), meta.modified().ok());
    let cache = CACHE.get_or_init(Default::default);
    if let Some((len, time, read)) = cache.lock().ok()?.get(path)
        && (*len, *time) == stamp
    {
        return read.clone();
    }
    let read = (|| {
        let r = cfx_lua_assets::read_system(std::fs::File::open(path).ok()?, AssetType::Ycd).ok()?.ok()?;
        let clips = cfx_lua_assets::ycd::clips(&r)?;
        let complete = clips.iter().all(|c| c.full_name.is_some());
        let named = clips.iter().filter_map(|c| Some((c.name()?, c.seconds()))).collect();
        Some(Arc::new((named, complete)))
    })();
    cache.lock().ok()?.insert(path.to_path_buf(), (stamp.0, stamp.1, read.clone()));
    read
}

/// What is known of a dict's clips: the workspace's stream `.ycd` files of that
/// name when there are any (all of them must be readable), else the game's.
pub fn dict_clips(ws: &Workspace, dict: &str) -> Option<ClipList> {
    let files: Vec<PathBuf> = ws.stream_files(dict).into_iter().filter(|(_, _, ty)| *ty == AssetType::Ycd).map(|(p, _, _)| p).collect();
    if !files.is_empty() {
        let mut list = ClipList { clips: Vec::new(), complete: true, stream: true };
        for f in &files {
            let read = stream_clips(f)?;
            list.complete &= read.1;
            for c in &read.0 {
                if !list.clips.iter().any(|(n, _)| *n == c.0) {
                    list.clips.push(c.clone());
                }
            }
        }
        return Some(list);
    }
    let d = game().dict(dict)?;
    Some(ClipList { clips: d.clips().map(|(n, s)| (n.to_string(), Some(s))).collect(), complete: d.complete(), stream: false })
}

/// Whether a stream file is FiveM Asset Escrow (reads its first 4 bytes).
pub fn is_encrypted(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 4];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"FXAP"
}

/// The drawable of a stream model file (`.ydr` / `.yft`), system pages only;
/// `None` for escrow, damaged and other files.
pub fn stream_drawable(path: &Path, ty: AssetType) -> Option<cfx_lua_assets::drawable::Drawable> {
    let r = cfx_lua_assets::read_system(std::fs::File::open(path).ok()?, ty).ok()?.ok()?;
    match ty {
        AssetType::Ydr => cfx_lua_assets::drawable::ydr(&r),
        AssetType::Yft => cfx_lua_assets::drawable::yft(&r),
        _ => None,
    }
}

/// One line about a drawable: LODs, the high LOD's size, embedded textures.
pub fn drawable_summary(d: &cfx_lua_assets::drawable::Drawable) -> String {
    let lods = d.lods.iter().filter(|l| l.is_some()).count();
    let mut out = format!("{lods} LOD{}", if lods == 1 { "" } else { "s" });
    if let Some(Some(high)) = d.lods.first() {
        out += &format!(", {} triangles and {} vertices close up", high.triangles, high.vertices);
    }
    if !d.textures.is_empty() {
        let bytes: u64 = d.textures.iter().filter_map(cfx_lua_assets::ytd::Texture::bytes).sum();
        out += &format!(", {} embedded textures ({:.1} MiB)", d.textures.len(), bytes as f64 / f64::from(1 << 20));
    }
    out
}

/// The edit distance of `a` and `b` (bytes, any case) when it is at
/// most `k`. Stops at the first row past `k`: a scan of the game's 120,000
/// model names for every unknown name of a long config must stay cheap.
fn within(a: &[u8], b: &[u8], k: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > k {
        return None;
    }
    // On the stack up to 128 letters (game dict names reach 102).
    let mut stack = [0usize; 129];
    let mut heap = Vec::new();
    let row: &mut [usize] = if b.len() < stack.len() {
        &mut stack[..=b.len()]
    } else {
        heap.resize(b.len() + 1, 0);
        &mut heap
    };
    for (j, r) in row.iter_mut().enumerate() {
        *r = j;
    }
    for (i, &ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        let mut best = row[0];
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + usize::from(!ca.eq_ignore_ascii_case(&b[j - 1]))).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
            best = best.min(row[j]);
        }
        if best > k {
            return None;
        }
    }
    (row[b.len()] <= k).then_some(row[b.len()])
}

/// The game's model names within 2 letters of `len` long (the most a "did you
/// mean" accepts), from an index by length built on first use.
fn game_models_near<'a>(len: usize) -> impl Iterator<Item = &'a str> {
    static BY_LEN: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    let by_len = BY_LEN.get_or_init(|| {
        let mut v: Vec<Vec<&'static str>> = Vec::new();
        for m in game().models() {
            if v.len() <= m.len() {
                v.resize(m.len() + 1, Vec::new());
            }
            v[m.len()].push(m);
        }
        v
    });
    by_len[len.saturating_sub(2).min(by_len.len())..(len + 3).min(by_len.len())]
        .iter()
        .flatten()
        .map(|m| -> &'a str { m })
}

/// The closest name within 2 edits (1 for a name of up to 4 letters, which
/// two edits turn into almost any other), for "did you mean".
pub(crate) fn closest<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let lower = name.to_ascii_lowercase();
    let budget = if lower.len() <= 4 { 1 } else { 2 };
    // Which characters a name has: one edit adds or removes at most two, so a
    // name with more differences is skipped before the distance is computed.
    let chars = |s: &[u8]| {
        s.iter().fold(0u64, |m, &b| {
            let b = b.to_ascii_lowercase();
            m | 1
                << match b {
                    b'a'..=b'z' => b - b'a',
                    b'0'..=b'9' => 26 + b - b'0',
                    _ => 36 + b % 28,
                }
        })
    };
    let mine = chars(lower.as_bytes());
    candidates
        .filter(|c| {
            c.len().abs_diff(lower.len()) <= budget && (chars(c.as_bytes()) ^ mine).count_ones() as usize <= 2 * budget
        })
        .filter_map(|c| Some((within(lower.as_bytes(), c.as_bytes(), budget)?, c)))
        .min()
        .map(|(_, c)| c)
}

/// A string reference no list has, with a near miss: its code and message.
fn reference_problem(kind: RefKind, name: &str, mapper: Option<&str>) -> Option<(&'static str, String)> {
    let g = game();
    let upper = name.to_ascii_uppercase();
    let keys = |section: &str| g.references(section).iter().map(|(k, _)| *k).collect::<Vec<_>>();
    match kind {
        RefKind::RadioStation => {
            if upper == "OFF" || g.reference("radio-stations", &upper).is_some() {
                return None;
            }
            let mut names = keys("radio-stations");
            names.push("OFF");
            let c = closest(name, names.into_iter())?;
            Some(("fivem/unknown-radio-station", format!("No radio station is called `{name}`. Did you mean `{c}`?")))
        }
        RefKind::Zone => {
            if g.reference("zones", name).is_some() {
                return None;
            }
            if g.reference("zones", &upper).is_some() {
                return Some((
                    "fivem/unknown-zone",
                    format!("`GetNameOfZone` returns upper case: `{name}` never equals it, `{upper}` does."),
                ));
            }
            let c = closest(name, keys("zones").into_iter())?;
            Some(("fivem/unknown-zone", format!("No zone is called `{name}`. Did you mean `{c}`?")))
        }
        RefKind::KeyMapper => {
            if g.reference("key-mappers", &upper).is_some() {
                return None;
            }
            let c = closest(name, keys("key-mappers").into_iter())?;
            Some((
                "fivem/unknown-key-mapping",
                format!("No input mapper is called `{name}`. Did you mean `{}`?", c.to_ascii_lowercase()),
            ))
        }
        // A one-character key is one edit from every other one.
        RefKind::Key if name.len() > 1 => {
            let mapper = mapper?.to_ascii_uppercase();
            let section = format!("keys:{mapper}");
            let list = keys(&section);
            if name.is_empty() || list.is_empty() || g.reference(&section, &upper).is_some() {
                return None;
            }
            let c = closest(name, list.into_iter())?;
            let m = mapper.to_ascii_lowercase();
            Some((
                "fivem/unknown-key-mapping",
                format!("The `{m}` input mapper has no key `{name}`. Did you mean `{c}`?"),
            ))
        }
        _ => None,
    }
}

/// The `fivem/unknown-model` message. A name that differs from the suggestion
/// only in its trailing number (`tampa5` for `tampa3`) is often an addon
/// vehicle whose resource is not in the workspace.
fn model_message(name: &str, suggestion: &str) -> String {
    let stem = |s: &str| s.trim_end_matches(|c: char| c.is_ascii_digit()).to_ascii_lowercase();
    let addon = name.ends_with(|c: char| c.is_ascii_digit()) && stem(name) == stem(suggestion);
    let tail = if addon {
        format!(", or is the resource that streams `{name}` missing from the workspace")
    } else {
        String::new()
    };
    format!("No GTA V model or stream file of the workspace is called `{name}`. Did you mean `{suggestion}`{tail}?")
}

/// `fivem/unknown-anim-clip`, `fivem/unknown-model`, `fivem/unknown-anim-dict`.
/// A clip is reported only against a complete list of its dict; a model or a
/// dict only when a close name exists (a typo), since it may come from a
/// resource outside the workspace.
pub(crate) fn lints(ws: &Workspace, parse: &Parse, text: &str, push: &mut dyn FnMut(&'static str, TextRange, String)) {
    let g = game();
    // A config lists the same names many times: each is looked up once.
    let mut known_models: HashSet<String> = HashSet::new();
    let mut model_hints: HashMap<String, Option<String>> = HashMap::new();
    let mut stream_models: Option<Vec<(&str, usize)>> = None;
    let mut weapon_hints: HashMap<String, Option<String>> = HashMap::new();
    for a in asset_args(parse, text) {
        if a.name.is_empty() || !a.checked {
            continue;
        }
        match a.role {
            Clip => {
                let Some(dict) = a.dict.as_deref() else { continue };
                let Some(list) = dict_clips(ws, dict) else { continue };
                if !list.complete || list.seconds(&a.name).is_some() {
                    continue;
                }
                // A typo, or the clip of a sibling dict (`amb@x@idle_b` / `exit`
                // lives in `amb@x@exit`).
                let lower = a.name.to_ascii_lowercase();
                let sibling = || {
                    let family = dict.to_ascii_lowercase();
                    let family = family.rsplit_once('@')?.0.to_string() + "@";
                    g.dicts().find(|d| d.name.starts_with(&family) && d.clip(&lower).is_some()).map(|d| d.name)
                };
                let hint = match closest(&a.name, list.clips.iter().map(|(n, _)| n.as_str())) {
                    Some(c) => format!(" Did you mean `{c}`?"),
                    None => sibling().map(|d| format!(" `{d}` has it.")).unwrap_or_default(),
                };
                let from = if list.stream { "the workspace's stream file" } else { "GTA V" };
                push("fivem/unknown-anim-clip", a.content, format!("`{dict}` ({from}) has no clip `{}`.{hint}", a.name));
            }
            Model => {
                let lower = a.name.to_ascii_lowercase();
                if known_models.contains(&lower) {
                    continue;
                }
                if g.has_model(&lower) || ws.stream_files(&lower).iter().any(|(_, _, ty)| *ty != AssetType::Ycd) {
                    known_models.insert(lower);
                    continue;
                }
                let hint = model_hints.entry(lower).or_insert_with_key(|lower| {
                    let stream = stream_models.get_or_insert_with(|| ws.stream_names(false));
                    closest(&a.name, stream.iter().map(|(n, _)| *n).chain(game_models_near(lower.len())))
                        .map(str::to_string)
                });
                if let Some(c) = hint {
                    push("fivem/unknown-model", a.content, model_message(&a.name, c));
                }
            }
            AssetRole::Ref(kind) => {
                if let Some((code, message)) = reference_problem(kind, &a.name, a.dict.as_deref()) {
                    push(code, a.content, message);
                }
            }
            AssetRole::Weapon(kind) => {
                let upper = a.name.to_ascii_uppercase();
                if g.weapon(&upper).is_some() {
                    continue;
                }
                // Only a near miss of a game name: the workspace's own weapon
                // metas are read for those alone.
                let hint = weapon_hints.entry(upper).or_insert_with_key(|upper| {
                    let c = closest(upper, g.weapons().filter(|w| WeaponKind::of(w) == Some(kind)))?;
                    (!ws.weapon_names().contains(upper)).then(|| c.to_string())
                });
                if let Some(c) = hint {
                    let noun = kind.noun();
                    push(
                        "fivem/unknown-weapon",
                        a.content,
                        format!(
                            "No GTA V {noun} or weapon meta of the workspace is called `{}`. Did you mean `{c}`?",
                            a.name
                        ),
                    );
                }
            }
            Dict => {
                if g.dict(&a.name).is_some() || ws.stream_files(&a.name).iter().any(|(_, _, ty)| *ty == AssetType::Ycd) {
                    continue;
                }
                let stream = ws.stream_names(true);
                if let Some(c) = closest(&a.name, stream.iter().map(|(n, _)| *n).chain(g.dicts().map(|d| d.name))) {
                    push("fivem/unknown-anim-dict", a.content, format!("No GTA V animation dictionary or stream file of the workspace is called `{}`. Did you mean `{c}`?", a.name));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_message_names_a_missing_addon() {
        assert_eq!(
            model_message("tampa5", "tampa3"),
            "No GTA V model or stream file of the workspace is called `tampa5`. Did you mean `tampa3`, or is the resource that streams `tampa5` missing from the workspace?"
        );
        assert_eq!(
            model_message("adderr", "adder"),
            "No GTA V model or stream file of the workspace is called `adderr`. Did you mean `adder`?"
        );
        assert!(!model_message("bimx", "bmx").contains("resource"));
    }

    fn all(src: &str) -> Vec<(AssetRole, String, Option<String>)> {
        let p = crate::parse(src);
        asset_args(&p, src).into_iter().map(|a| (a.role, a.name, a.dict)).collect()
    }

    #[test]
    fn natives_and_positions() {
        let src = "RequestModel('prop_a')\nCreatePed(4, `x`, 0, 0, 0)\nCreatePed(4, 'a_m_y_x', 0)\nTaskPlayAnim(ped, 'amb@a', 'idle', 8.0)\nPlayEntityAnim(e, 'clip1', 'dict1')\nlib.requestAnimDict('d2')\n";
        assert_eq!(
            all(src),
            vec![
                (Model, "prop_a".into(), None),
                (Model, "x".into(), None),
                (Model, "a_m_y_x".into(), None),
                (Dict, "amb@a".into(), None),
                (Clip, "idle".into(), Some("amb@a".into())),
                (Clip, "clip1".into(), Some("dict1".into())),
                (Dict, "dict1".into(), None),
                (Dict, "d2".into(), None),
            ]
        );
    }

    #[test]
    fn hashers_only_inside_model_arguments() {
        assert_eq!(all("CreateObject(joaat('prop_b'), 0, 0, 0)"), vec![(Model, "prop_b".into(), None)]);
        assert_eq!(all("CreateObject(GetHashKey('prop_c'), 0)"), vec![(Model, "prop_c".into(), None)]);
        // A game weapon name is hovered wherever it is written.
        assert_eq!(all("local h = joaat('weapon_pistol')"), vec![(W, "weapon_pistol".into(), None)]);
        assert!(all("local h = joaat('prop_d')").is_empty());
        assert!(all("TaskPlayAnim(ped, joaat('d'), 'c')").iter().all(|(r, _, _)| *r == Clip));
        assert_eq!(all("GiveWeaponToPed(ped, joaat('weapon_pistol'), 1)"), vec![(W, "weapon_pistol".into(), None)]);
    }

    #[test]
    fn backticks_only_in_model_positions() {
        assert_eq!(all("CreateVehicle(`adder`, 0, 0, 0)"), vec![(Model, "adder".into(), None)]);
        assert_eq!(all("IsVehicleModel(veh, `bmx`)"), vec![(Model, "bmx".into(), None)]);
        assert_eq!(all("CreateModelSwap(0, 0, 0, 5.0, `a`, `b`, false)").len(), 2);
        // Not a model; a game weapon name, hovered as one.
        assert_eq!(all("local h = `weapon_pistol`"), vec![(W, "weapon_pistol".into(), None)]);
        assert!(all("TaskPlayAnim(ped, `d`, 'c')").iter().all(|(r, _, _)| *r == Clip));
    }

    #[test]
    fn helpers_comparisons_and_fields() {
        assert_eq!(all("ESX.Game.SpawnVehicle('adder', c, h)"), vec![(Model, "adder".into(), None)]);
        assert_eq!(all("QBCore.Functions.SpawnVehicle(src, 'adder', c)"), vec![(Model, "adder".into(), None)]);
        assert_eq!(all("if GetEntityModel(v) == `flatbed` then end"), vec![(Model, "flatbed".into(), None)]);
        // Asking whether an entity is a model is correct for a model the
        // server lacks: completed and hovered, not checked.
        let src =
            "if GetEntityModel(v) == `x` or IsVehicleModel(v, `y`) or IsModelValid('z') then CreateVehicle('w') end";
        let p = crate::parse(src);
        let checked: Vec<(String, bool)> = asset_args(&p, src).into_iter().map(|a| (a.name, a.checked)).collect();
        assert_eq!(checked, [("x".into(), false), ("y".into(), false), ("z".into(), false), ("w".into(), true)]);
        assert_eq!(all("if joaat('bus') ~= GetEntityModel(v) then end"), vec![(Model, "bus".into(), None)]);
        // Never equal: not taken for a model.
        assert!(all("if GetEntityModel(v) == 'adder' then end").is_empty());
        assert!(all("if GetEntityModel(v) > `adder` then end").is_empty());
        assert_eq!(
            all("local t = { model = `adder`, propModel = joaat('prop_a'), weapon = `weapon_pistol` }"),
            vec![(Model, "adder".into(), None), (Model, "prop_a".into(), None), (W, "weapon_pistol".into(), None)]
        );
        let p = crate::parse("local t = { model = 'iphone', vehicle = `adder` }");
        let checked: Vec<(String, bool)> = asset_args(&p, "local t = { model = 'iphone', vehicle = `adder` }")
            .into_iter()
            .map(|a| (a.name, a.checked))
            .collect();
        assert_eq!(checked, [("iphone".to_string(), false), ("adder".to_string(), true)]);
    }

    #[test]
    fn numbers_are_hashes() {
        let src = "CreateObject(-1234, 0)\nCreateObject(0x7B, 0)\nRequestModel(123)\nlocal t = { model = 5 }\nGetAnimDuration(5, 'c')";
        let p = crate::parse(src);
        let got: Vec<(String, Option<u32>, bool)> =
            asset_args(&p, src).into_iter().filter(|a| a.role == Model).map(|a| (a.name, a.hash, a.checked)).collect();
        assert_eq!(
            got,
            [
                ("-1234".to_string(), Some(-1234i32 as u32), false),
                ("0x7B".to_string(), Some(0x7b), false),
                ("123".to_string(), Some(123), false),
                ("5".to_string(), Some(5), false)
            ]
        );
        assert_eq!(number_hash("4294967295"), Some(u32::MAX));
        assert_eq!(number_hash("4294967296"), None);
        assert_eq!(number_hash("1.5"), None);
    }

    #[test]
    fn weapon_positions() {
        let src = "GiveWeaponToPed(ped, `WEAPON_PISTL`, 1)\nGiveWeaponComponentToPed(ped, 'WEAPON_PISTOL', 'COMPONENT_PISTOL_CLIP_02')\nSetPedAmmoByType(ped, `AMMO_PISTL`, 1)\nCreatePickup(`PICKUP_HEALTH_STANDARD`, 0, 0, 0)\nHasPedGotWeapon(ped, `WEAPON_PISTL`)\nxPlayer.addWeapon('WEAPON_SMGG', 50)\nlocal cfg = { weapon = 'WEAPON_CARBINERIFLE' }\nif GetSelectedPedWeapon(ped) == -1569615261 then end\n";
        let p = crate::parse(src);
        let got: Vec<(AssetRole, String, bool, bool)> =
            asset_args(&p, src).into_iter().map(|a| (a.role, a.name, a.checked, a.loose)).collect();
        assert_eq!(
            got,
            [
                (W, "WEAPON_PISTL".to_string(), true, false),
                (W, "WEAPON_PISTOL".to_string(), true, false),
                (C, "COMPONENT_PISTOL_CLIP_02".to_string(), true, false),
                (A, "AMMO_PISTL".to_string(), true, false),
                (P, "PICKUP_HEALTH_STANDARD".to_string(), true, false),
                (W, "WEAPON_PISTL".to_string(), false, false),
                (W, "WEAPON_SMGG".to_string(), true, false),
                (W, "WEAPON_CARBINERIFLE".to_string(), false, true),
                (W, "-1569615261".to_string(), false, false),
            ]
        );
        assert_eq!(game().weapon_by_hash(-1569615261i32 as u32), Some("WEAPON_UNARMED"));
        assert_eq!(game().weapon_label("weapon_pistol"), Some("Pistol"));
    }

    #[test]
    fn weapon_lint_counts_the_workspace_metas() {
        let root = std::env::temp_dir().join(format!("cfx-weapons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let write = |rel: &str, text: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        write("guns/fxmanifest.lua", "data_file 'WEAPONINFO_FILE' 'meta/weapons.meta'");
        write("guns/meta/weapons.meta", "<Item type=\"CWeaponInfo\"><Name>WEAPON_PISTOLX</Name></Item>");
        write("use/fxmanifest.lua", "client_script 'a.lua'");
        let ws = Workspace::scan(std::slice::from_ref(&root));
        let src = "GiveWeaponToPed(ped, `WEAPON_PISTOLX`, 1)\nGiveWeaponToPed(ped, `WEAPON_PISTL`, 1)\nGiveWeaponToPed(ped, `WEAPON_MYADDON`, 1)\nHasPedGotWeapon(ped, `WEAPON_PISTL`)\n";
        let p = crate::parse(src);
        let mut found = Vec::new();
        lints(&ws, &p, src, &mut |code, r, m| found.push((code, src[r].to_string(), m)));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].1, "WEAPON_PISTL");
        assert!(found[0].2.contains("Did you mean `WEAPON_PISTOL`?"), "{}", found[0].2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reference_lints_take_near_misses_only() {
        let ws = Workspace::scan(&[]);
        let src = [
            "SetVehRadioStation(veh, 'RADIO_02_POPP')",
            "SetVehRadioStation(veh, 'OFF')",
            "SetVehRadioStation(veh, radio)",
            "SetVehRadioStation(veh, 'MY_CUSTOM_STATION_FM')",
            "if GetNameOfZone(x, y, z) == 'ALAMO' then end",
            "if GetNameOfZone(x, y, z) == 'alamo' then end",
            "if GetNameOfZone(x, y, z) == 'ALAMOO' then end",
            "RegisterKeyMapping('a', 'A', 'keyboard', 'e')",
            "RegisterKeyMapping('a', 'A', 'keyboard', '')",
            "RegisterKeyMapping('a', 'A', 'keybord', 'E')",
            "RegisterKeyMapping('a', 'A', 'KEYBOARD', 'F55')",
            "RegisterKeyMapping('a', 'A', 'MOUSE_WHEEL', 'IOM_WHEEL_UP')",
            "RegisterKeyMapping('a', 'A', 'keyboard', '~')",
            "IsControlJustPressed(0, 9999)",
        ]
        .join("\n");
        let p = crate::parse(&src);
        let mut found = Vec::new();
        lints(&ws, &p, &src, &mut |code, r, m| found.push((code, src[r].to_string(), m)));
        let got: Vec<(&str, &str)> = found.iter().map(|(c, n, _)| (*c, n.as_str())).collect();
        assert_eq!(
            got,
            [
                ("fivem/unknown-radio-station", "RADIO_02_POPP"),
                ("fivem/unknown-zone", "alamo"),
                ("fivem/unknown-zone", "ALAMOO"),
                ("fivem/unknown-key-mapping", "keybord"),
                ("fivem/unknown-key-mapping", "F55"),
            ],
            "{found:?}"
        );
        assert!(found[1].2.contains("`ALAMO` does"), "{}", found[1].2);
    }

    #[test]
    fn a_number_is_found_from_its_first_digit() {
        let src = "SetBlipColour(blip, 5)";
        let p = crate::parse(src);
        let a = asset_at(&p, src, TextSize::from(20)).expect("at the digit");
        assert_eq!(a.name, "5");
        assert!(asset_at(&p, src, TextSize::from(19)).is_none());
    }

    const LONG: &str =
        "anim@scripted@heist@ig25_beach@male@exit_to_beach_enter_from_the_heist_island_long_clip_name_xx";
    const LONG2: &str =
        "anim@scripted@heist@ig25_beach@male@exit_to_beach_enter_from_the_heist_island_long_clip_name_x";

    #[test]
    fn bounded_distance_matches_full_distance() {
        let words = [
            "adder",
            "adderr",
            "flatbed",
            "flatbed3",
            "tampa",
            "tampa5",
            "bmx",
            "bimx",
            "gtr",
            "fcr",
            "prop_cs_burgr_01",
            "prop_cs_burger_01",
            "",
            "a",
            LONG,
            LONG2,
        ];
        for a in words {
            for b in words {
                let d = crate::workspace::distance(a, b);
                for k in 0..=3 {
                    assert_eq!(within(a.as_bytes(), b.as_bytes(), k), (d <= k).then_some(d), "{a} {b} {k}");
                }
            }
        }
        assert_eq!(closest("gtr", ["fcr", "gt"].into_iter()), Some("gt"));
        assert_eq!(closest("ADDERR", ["adder"].into_iter()), Some("adder"));
        let long = "x".repeat(200);
        assert_eq!(within(long.as_bytes(), (long.clone() + "y").as_bytes(), 2), Some(1));
    }

    #[test]
    fn clip_dict_only_when_literal() {
        assert_eq!(all("TaskPlayAnim(ped, dict, 'idle')"), vec![(Clip, "idle".into(), None)]);
        assert!(all("print('prop_a')").is_empty());
    }

    #[test]
    fn at_cursor() {
        let src = "RequestAnimDict('amb@wo')";
        let p = crate::parse(src);
        let a = asset_at(&p, src, TextSize::from(20)).unwrap();
        assert_eq!((a.role, a.name.as_str()), (Dict, "amb@wo"));
        assert!(asset_at(&p, src, TextSize::from(5)).is_none());
        // Unterminated string while typing.
        let src = "TaskPlayAnim(ped, 'amb@wo', 'id";
        let p = crate::parse(src);
        let a = asset_at(&p, src, TextSize::from(src.len() as u32)).unwrap();
        assert_eq!((a.role, a.name.as_str(), a.dict.as_deref()), (Clip, "id", Some("amb@wo")));
    }
}
