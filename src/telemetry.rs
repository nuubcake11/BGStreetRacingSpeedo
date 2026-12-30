unsafe fn read<T: Copy>(at: u64) -> Option<T> {
    crate::read_mem::<T>(at as usize)
}
const UI_FRONTEND_ACTIVE: usize = 0x0984_8c01;
const USER_PAUSE: usize = 0x0abb_e2e0;
const MENU_PAUSE: usize = 0x0abb_e2e1;
const SYS_PAUSE: usize = 0x0744_6278;
const LOCAL_PLAYER: usize = 0x0ab5_6e38;
pub const CAM_GAMEPLAY_DIRECTOR: usize = 0x099f_ece8;
const CAM_DOMINANT_DIRECTOR: usize = 0x098c_14e8;
const CAM_DIRECTOR_STACK_COUNT: usize = 0x098c_14f4;
const CAM_DIRECTOR_STACK: usize = 0x098c_14f8;
struct CompStore {
    stride: usize,
    map: usize,
    pools: usize,
    handle_type: u32,
}

const PED_COMPS: CompStore = CompStore {
    stride: 0x0abb_eecc,
    map: 0x0abb_eed8,
    pools: 0x0abb_eee8,
    handle_type: 0x0006_0000,
};
const VEH_COMPS: CompStore = CompStore {
    stride: 0x0abb_dfe4,
    map: 0x0abb_dff0,
    pools: 0x0abb_e000,
    handle_type: 0x0004_0000,
};
const VEH_COMP_TRANSMISSION: usize = 0x10;
const VEH_COMP_POWERTRAIN: usize = 0x12;
const POWER_ENGINE_COUNT_OFF: u64 = 0xec;
const POWER_ENGINES_OFF: u64 = 0xf0;
const ENGINE_SPEED_OFF: u64 = 0x34;
const TRANS_THROTTLE_OFF: u64 = 0x70;
const TRANS_GEAR_OFF: u64 = 0xd4;
const TRANS_FIRST_GEAR_OFF: u64 = 0xf8;
const PED_COMP_VEH_ALT: usize = 0x46;
const PED_COMP_VEHICLE: usize = 0x47;
const PED_IN_VEHICLE_BIT: u32 = 0x20;
const INVALID_HANDLE_IDX: u32 = 0x0001_ffff;
const ENTITY_TYPE_VEHICLE: u8 = 2;
const ENTITY_TYPE_PED: u8 = 3;
const MODEL_TYPE_MASK: u8 = 0x07;
const MODEL_TYPE_VEHICLE: u8 = 5;
const VEH_MODEL_TYPE_OFF: u64 = 0x1dc;
// Vehicle types from Villain-FPV 1.5.2 drivecam. Cars are 0, quads 2 and motorcycles 7.
const VEH_TYPE_PLANE: u32 = 1;
const VEH_TYPE_HELI: u32 = 5;
const VEH_TYPE_BLIMP: u32 = 6;
const VEH_TYPE_BICYCLE: u32 = 8;
const VEH_TYPE_BOAT: u32 = 9;
const VEH_TYPE_KAYAK: u32 = 10;
const VEH_TYPE_WATERCRAFT_ALT: u32 = 11;

/// The gauges that mean something in a vehicle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gauges {
    /// Road vehicles: everything.
    All,
    /// Boats and aircraft: speed and RPM.
    Engine,
    /// Bicycles, kayaks and anything without engine data: speed.
    Speed,
}
impl Gauges {
    /// An unknown type counts as a road vehicle.
    fn of(kind: Option<u32>, engine: bool) -> Self {
        match kind {
            Some(VEH_TYPE_BICYCLE | VEH_TYPE_KAYAK) => Self::Speed,
            Some(
                VEH_TYPE_PLANE
                | VEH_TYPE_HELI
                | VEH_TYPE_BLIMP
                | VEH_TYPE_BOAT
                | VEH_TYPE_WATERCRAFT_ALT,
            ) => {
                if engine {
                    Self::Engine
                } else {
                    Self::Speed
                }
            }
            _ => Self::All,
        }
    }
    pub fn rpm(self) -> bool {
        self != Self::Speed
    }
    /// Gear, boost, nitrous and the wheelspin light.
    pub fn road(self) -> bool {
        self == Self::All
    }
}
/// Boats, kayaks and aircraft, whose speed is commonly given in knots.
pub fn sails_or_flies(kind: Option<u32>) -> bool {
    matches!(
        kind,
        Some(
            VEH_TYPE_PLANE
                | VEH_TYPE_HELI
                | VEH_TYPE_BLIMP
                | VEH_TYPE_BOAT
                | VEH_TYPE_KAYAK
                | VEH_TYPE_WATERCRAFT_ALT
        )
    )
}
#[test]
fn gauges_by_type() {
    for kind in [None, Some(0), Some(2), Some(7), Some(99)] {
        assert_eq!(Gauges::of(kind, true), Gauges::All);
        assert_eq!(Gauges::of(kind, false), Gauges::All);
    }
    for kind in [1, 5, 6, 9, 11] {
        assert_eq!(Gauges::of(Some(kind), true), Gauges::Engine);
        assert_eq!(Gauges::of(Some(kind), false), Gauges::Speed);
    }
    for kind in [8, 10] {
        assert_eq!(Gauges::of(Some(kind), true), Gauges::Speed);
    }
}
pub fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}

fn ptr_ok_u16(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 1) == 0
}

fn global<T: Copy>(base: usize, rva: usize) -> Option<T> {
    crate::read_mem::<T>(base.checked_add(rva)?)
}

unsafe fn in_play(base: usize) -> bool {
    [UI_FRONTEND_ACTIVE, USER_PAUSE, MENU_PAUSE, SYS_PAUSE]
        .into_iter()
        .all(|flag| global::<u8>(base, flag) == Some(0))
        && global::<u64>(base, LOCAL_PLAYER).is_some_and(|player| player != 0)
}

unsafe fn gameplay_dominant(base: usize) -> bool {
    let dom = global::<u64>(base, CAM_DOMINANT_DIRECTOR);
    let gp = global::<u64>(base, CAM_GAMEPLAY_DIRECTOR);
    gp.is_some_and(ptr_ok) && dom == gp
}

/// Returns the gameplay director's composite render weight in `0..=1` from the finalized director stack.
unsafe fn gameplay_director_weight(base: usize) -> f32 {
    unsafe {
        let gp = global::<u64>(base, CAM_GAMEPLAY_DIRECTOR).unwrap_or(0);
        if !ptr_ok(gp) {
            return 0.0;
        }
        let count = global::<u32>(base, CAM_DIRECTOR_STACK_COUNT).unwrap_or(0);
        if count > 8 {
            return if gameplay_dominant(base) { 1.0 } else { 0.0 };
        }
        let mut total = 0.0f32;
        for i in 0..usize::try_from(count).unwrap_or(0) {
            let entry = (base + CAM_DIRECTOR_STACK + i * 16) as u64;
            if let (Some(ptr), Some(w)) = (read::<u64>(entry), read::<f32>(entry + 8))
                && ptr == gp
                && w.is_finite()
            {
                total += w.clamp(0.0, 1.0);
            }
        }
        total.clamp(0.0, 1.0)
    }
}

/// True while the player is looking through the gameplay camera with the game unpaused: false
/// in the pause menu and map, and while a cutscene or Photo Studio camera director has the view.
/// Also returns the two inputs for logging.
pub unsafe fn gameplay_view(base: usize) -> (bool, bool, f32) {
    unsafe {
        let play = in_play(base);
        let weight = gameplay_director_weight(base);
        (play && weight >= 0.5, play, weight)
    }
}
unsafe fn comp_with_size(
    base: usize,
    store: &CompStore,
    handle: u32,
    comp_id: usize,
) -> Option<(u64, u64)> {
    if (handle & 0x003e_0000) != store.handle_type {
        return None;
    }
    let ent_idx = (handle & INVALID_HANDLE_IDX) as usize;
    if ent_idx == INVALID_HANDLE_IDX as usize {
        return None;
    }
    unsafe {
        let stride = read::<u32>((base + store.stride) as u64)? as usize;
        let map = read::<u64>((base + store.map) as u64)?;
        let pools = read::<u64>((base + store.pools) as u64)?;
        if !(1..=512).contains(&stride) || comp_id >= stride || !ptr_ok_u16(map) || !ptr_ok(pools) {
            return None;
        }
        let slot = read::<u16>(map + ((ent_idx * stride + comp_id) * 2) as u64)?;
        if slot == 0xffff {
            return None;
        }
        let pool_base = read::<u64>(pools + (comp_id * 16) as u64)?;
        let elem_size = read::<u64>(pools + (comp_id * 16 + 8) as u64)?;
        if !ptr_ok(pool_base) || !(1..=0x4_0000).contains(&elem_size) {
            return None;
        }
        let comp = pool_base.checked_add(u64::from(slot).checked_mul(elem_size)?)?;
        ptr_ok(comp).then_some((comp, elem_size))
    }
}

unsafe fn ped_comp(base: usize, ped_handle: u32, comp_id: usize) -> Option<u64> {
    unsafe { comp_with_size(base, &PED_COMPS, ped_handle, comp_id).map(|(c, _)| c) }
}
unsafe fn vehicle_ped_is_in(base: usize, ped_handle: u32) -> Option<u64> {
    unsafe {
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEHICLE)
            && let (Some(flags), Some(veh)) = (read::<u32>(comp + 0x10), read::<u64>(comp + 0x898))
        {
            let veh = veh & !0x0f;
            if flags & PED_IN_VEHICLE_BIT != 0
                && ptr_ok(veh)
                && read::<u8>(veh + 0x30) == Some(ENTITY_TYPE_VEHICLE)
            {
                return Some(veh);
            }
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEH_ALT)
            && read::<u8>(comp + 0xdb2).is_some_and(|f| f & 1 != 0)
            && let Some(veh) = read::<u64>(comp + 0xda0)
        {
            let veh = veh & !0x0f;
            if ptr_ok(veh) && read::<u8>(veh + 0x30) == Some(ENTITY_TYPE_VEHICLE) {
                return Some(veh);
            }
        }
        None
    }
}

unsafe fn vehicle_type(veh: u64) -> Option<u32> {
    unsafe {
        let model_info = read::<u64>(veh + 0x20)?;
        if !ptr_ok(model_info)
            || read::<u8>(model_info + 0x99)? & MODEL_TYPE_MASK != MODEL_TYPE_VEHICLE
        {
            return None;
        }
        read::<u32>(model_info + VEH_MODEL_TYPE_OFF)
    }
}
pub struct Instruments {
    pub id: u32,
    pub gear: String,
    pub rpm: f32,
    pub gas: f32,
    pub veh: u64,
    pub kind: Option<u32>,
    pub show: Gauges,
}
pub fn instruments(base: usize) -> Option<Instruments> {
    unsafe {
        let ped = global::<u64>(base, LOCAL_PLAYER)?;
        if !ptr_ok(ped) || read::<u8>(ped + 0x30)? != ENTITY_TYPE_PED {
            return None;
        }
        let veh = vehicle_ped_is_in(base, read(ped + 0x9c)?)?;
        let kind = vehicle_type(veh);
        let mut engines = false;
        let id = read(veh + 0x9c)?;
        let mut rpm = 0.;
        let mut gas = 0.;
        let mut gear = "-".to_string();
        if let Some((p, _)) = comp_with_size(base, &VEH_COMPS, id, VEH_COMP_POWERTRAIN) {
            gas = read::<f32>(p + 0x128)
                .filter(|v| v.is_finite())
                .unwrap_or(0.);
            if read::<u32>(p + POWER_ENGINE_COUNT_OFF).unwrap_or(0) > 0
                && let Some(engine) = read::<u64>(p + POWER_ENGINES_OFF).filter(|p| ptr_ok(*p))
            {
                engines = true;
                rpm = read::<f32>(engine + ENGINE_SPEED_OFF)
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.)
                    * 9.549297;
            }
        }
        if let Some((t, _)) = comp_with_size(base, &VEH_COMPS, id, VEH_COMP_TRANSMISSION) {
            gas = read::<f32>(t + TRANS_THROTTLE_OFF)
                .filter(|v| v.is_finite())
                .unwrap_or(gas);
            if let (Some(g), Some(first)) = (
                read::<i32>(t + TRANS_GEAR_OFF),
                read::<i32>(t + TRANS_FIRST_GEAR_OFF),
            ) {
                gear = if g >= 0 && Some(g) == read::<i32>(t + 0xf4) {
                    "R".into()
                } else if g < first {
                    "N".into()
                } else {
                    (g.saturating_sub(first).min(98) + 1).to_string()
                };
            }
        }
        Some(Instruments {
            id,
            gear,
            rpm: rpm.clamp(0., 10000.),
            gas: gas.clamp(0., 1.),
            veh,
            kind,
            show: Gauges::of(kind, engines),
        })
    }
}

// Driven-wheel contact and slip fields from Villain-FPV 1.5.2 hud_telemetry.
pub fn wheelspin(base: usize, id: u32, veh: u64) -> Option<bool> {
    unsafe {
        let (drive, size) = comp_with_size(base, &VEH_COMPS, id, 0x32)?;
        if size < 0xa0 || read::<u64>(drive + 8)? & !15 != veh {
            return None;
        }
        let count = read::<u32>(drive + 0x94)?;
        let list = read::<u64>(drive + 0x98)?;
        if !(1..=16).contains(&count) || !ptr_ok(list) {
            return None;
        }
        for i in 0..count {
            let Some(w) = read::<u64>(list + u64::from(i) * 8).filter(|v| ptr_ok(*v)) else {
                continue;
            };
            if read::<u32>(w + 0x1198).unwrap_or(0) & 0x10 == 0
                || read::<u32>(w + 0xa0).unwrap_or(0) == 0
            {
                continue;
            }
            if let (Some(radius), Some(turn), Some(road)) = (
                read::<f32>(w + 0x1290),
                read::<f32>(w + 0x14),
                read::<f32>(w + 0xb94),
            ) && slipping(radius, turn, road)
            {
                return Some(true);
            }
        }
        Some(false)
    }
}
fn slipping(radius: f32, turn: f32, road: f32) -> bool {
    let tread = (turn * radius).abs();
    radius > 0. && tread < 1000. && tread - road.abs() > (road.abs() * 0.18).max(1.)
}
#[test]
fn slip_thresholds() {
    assert!(slipping(0.35, 30., 4.));
    assert!(!slipping(0.35, 30., 10.));
    assert!(!slipping(0.35, 1., 0.));
    assert!(!slipping(0.35, f32::NAN, 0.));
}
