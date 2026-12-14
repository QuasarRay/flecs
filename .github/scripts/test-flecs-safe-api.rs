// External Rust consumer of the C2Rust-produced Flecs library.
// This source is never copied into or used to change the generated crate.
use flecs_rs::src::{
    datastructures::vec::{ecs_vec_clear, ecs_vec_count, ecs_vec_size, ecs_vec_t},
    query::validator::{
        ecs_term_is_initialized, ecs_term_match_0, ecs_term_ref_is_set, ecs_term_ref_t, ecs_term_t,
        EcsIsEntity,
    },
    storage::table::ecs_table_t,
};

#[test]
fn vector_readers_are_safe_and_preserve_values() {
    let v = ecs_vec_t {
        array: std::ptr::null_mut(),
        count: 4,
        size: 12,
    };
    assert_eq!((v.count(), v.size()), (4, 12));
    // SAFETY: v is an initialized record and alive for both C ABI calls.
    assert_eq!(
        unsafe { (ecs_vec_count(&v), ecs_vec_size(&v)) },
        (v.count(), v.size())
    );
}

#[test]
fn nested_query_predicates_agree_with_the_c_abi() {
    let empty = ecs_term_ref_t {
        id: 0,
        name: std::ptr::null(),
    };
    let named = ecs_term_ref_t {
        id: 0,
        name: c"name".as_ptr(),
    };
    let entity = ecs_term_ref_t {
        id: EcsIsEntity,
        name: std::ptr::null(),
    };
    for (first, initialized) in [(empty, false), (named, true), (entity, true)] {
        let term = ecs_term_t {
            id: 0,
            src: first,
            first,
            second: empty,
            trav: 0,
            inout: 0,
            oper: 0,
            field_index: 0,
            flags_: 0,
        };
        assert_eq!(term.first.is_set(), initialized);
        assert_eq!(term.is_initialized(), initialized);
        // SAFETY: Both records are initialized and all name pointers are null
        // or point at a live C string for the duration of these calls.
        let original = unsafe {
            (
                ecs_term_ref_is_set(&term.first),
                ecs_term_is_initialized(&term),
                ecs_term_match_0(&term),
            )
        };
        assert_eq!(
            (term.first.is_set(), term.is_initialized(), term.match_0()),
            original
        );
    }
}

#[test]
fn table_column_reader_has_a_safe_shared_reference_signature() {
    // Constructing and owning a table is not part of this safe API yet.
    let _: fn(&ecs_table_t) -> i32 = ecs_table_t::column_count;
}

#[test]
fn vector_clear_is_safe_and_only_resets_count() {
    let mut storage = [0_u8; 12];
    let array = storage.as_mut_ptr().cast();
    let make = || ecs_vec_t {
        array,
        count: 4,
        size: 12,
    };
    let (mut safe, mut c) = (make(), make());
    let clear: fn(&mut ecs_vec_t) = ecs_vec_t::clear;
    clear(&mut safe);
    // SAFETY: c is a live, initialized record with exclusive access.
    unsafe { ecs_vec_clear(&mut c) };
    assert_eq!((safe.array, safe.count(), safe.size()), (array, 0, 12));
    assert_eq!(
        (safe.array, safe.count(), safe.size()),
        (c.array, c.count(), c.size())
    );
}

#[test]
fn bitset_has_a_safe_owned_initial_value() {
    use flecs_rs::src::datastructures::bitset::{ecs_bitset_t, flecs_bitset_init};
    let owned = ecs_bitset_t::default();
    let mut slot = std::mem::MaybeUninit::uninit();
    let original = unsafe {
        // The original C initializer writes all fields before any read.
        flecs_bitset_init(slot.as_mut_ptr());
        slot.assume_init()
    };
    assert_eq!(
        (owned.data, owned.count, owned.size),
        (std::ptr::null_mut(), 0, 0)
    );
    assert_eq!(
        (owned.data, owned.count, owned.size),
        (original.data, original.count, original.size)
    );
}

#[test]
fn vector_methods_are_available_across_generated_modules() {
    use flecs_rs::src::{commands, world};
    let mut vec: commands::ecs_vec_t = ecs_vec_t {
        array: std::ptr::null_mut(),
        count: 6,
        size: 12,
    };
    assert_eq!(vec.count(), 6);
    vec.clear();
    let same_vec: world::ecs_vec_t = vec;
    assert_eq!((same_vec.count(), same_vec.size()), (0, 12));
}

#[test]
fn initialized_bitsets_share_the_same_rust_type() {
    use flecs_rs::src::{datastructures::bitset, storage::table, world};
    let from_table = table::ecs_bitset_t::default();
    let from_bitset: bitset::ecs_bitset_t = from_table;
    let from_world: world::ecs_bitset_t = from_bitset;
    assert!(from_world.data.is_null());
    assert_eq!((from_world.count, from_world.size), (0, 0));
}

#[test]
fn shared_query_terms_support_safe_predicates_on_both_paths() {
    use flecs_rs::src::query::{api, validator};
    let absent = api::ecs_term_ref_t {
        id: 0,
        name: std::ptr::null(),
    };
    let first: validator::ecs_term_ref_t = api::ecs_term_ref_t {
        id: 21,
        name: std::ptr::null(),
    };
    let term: api::ecs_term_t = validator::ecs_term_t {
        id: 0,
        src: absent,
        first,
        second: absent,
        trav: 0,
        inout: 0,
        oper: 0,
        field_index: 0,
        flags_: 0,
    };
    assert!(!absent.is_set());
    assert!(first.is_set());
    assert!(term.is_initialized());
    assert!(!term.match_0());
}

#[test]
fn table_type_api_returns_a_borrow_tied_to_the_table() {
    use flecs_rs::src::storage::table::ecs_type_t;
    let _: for<'a> fn(&'a ecs_table_t) -> &'a ecs_type_t = ecs_table_t::table_type;
}

#[test]
fn allocator_records_are_interoperable_without_pointer_casts() {
    use flecs_rs::src::{
        datastructures::{allocator, block_allocator, sparse},
        world,
    };
    let _: fn(&sparse::ecs_sparse_t) -> &world::ecs_sparse_t = |s| s;
    let _: fn(*mut allocator::ecs_allocator_t) -> *mut sparse::ecs_allocator_t = |a| a;
    let _: fn(&allocator::ecs_allocator_t) -> &block_allocator::ecs_block_allocator_t =
        |a| &a.chunks;
    let _: fn(&world::ecs_sparse_t) -> *mut allocator::ecs_allocator_t = |s| s.allocator;
}

#[test]
fn shared_sparse_records_expose_a_checked_length() {
    use flecs_rs::src::{
        datastructures::{sparse::flecs_sparse_count, vec::ecs_vec_t},
        world::ecs_sparse_t,
    };
    let empty = ecs_vec_t {
        array: std::ptr::null_mut(),
        count: 0,
        size: 0,
    };
    let record = |count| ecs_sparse_t {
        dense: empty,
        pages: empty,
        size: 0,
        count,
        max_id: 0,
        allocator: std::ptr::null_mut(),
        page_allocator: std::ptr::null_mut(),
    };
    for count in [0, 1, 2, 42, i32::MAX] {
        let value = record(count);
        // The helper only accesses the live count field for these inputs.
        let original = unsafe { flecs_sparse_count(&value) };
        assert_eq!(value.checked_len(), usize::try_from(original).ok());
    }
    assert_eq!(record(-1).checked_len(), None);
    assert_eq!(record(i32::MIN).checked_len(), None);
    assert_eq!(unsafe { flecs_sparse_count(std::ptr::null()) }, 0);
}

#[test]
fn table_type_borrow_is_usable_across_generated_modules() {
    use flecs_rs::src::{entity, query::api};
    let _: for<'a> fn(&'a ecs_table_t) -> &'a entity::ecs_type_t = ecs_table_t::table_type;
    let _: fn(&entity::ecs_type_t) -> &api::ecs_type_t = |t| t;
}

#[test]
fn table_count_and_capacity_have_safe_scalar_signatures() {
    let _: fn(&ecs_table_t) -> i32 = ecs_table_t::count;
    let _: fn(&ecs_table_t) -> i32 = ecs_table_t::size;
}

#[test]
fn shared_flecs_time_conversion_agrees_bit_for_bit_with_c() {
    use flecs_rs::src::{misc, os_api};
    for (sec, nanosec) in [
        (0, 0),
        (0, 1),
        (22, 250_000_000),
        (u32::MAX, u32::MAX),
    ] {
        let t = os_api::ecs_time_t { sec, nanosec };
        // This pure by-value C operation reads no external state.
        let expected = unsafe { misc::ecs_time_to_double(t) };
        assert_eq!(t.as_secs_f64().to_bits(), expected.to_bits());
    }
}

#[test]
fn shared_flecs_time_subtraction_preserves_borrow_and_wrapping() {
    use flecs_rs::src::{misc, os_api};
    let make = |(sec, nanosec)| os_api::ecs_time_t { sec, nanosec };
    for (a, b, expected) in [
        ((4, 100), (1, 200), (2, 999_999_900)),
        ((1, 3), (2, 2), (u32::MAX, 1)),
        ((0, 0), (0, u32::MAX), (u32::MAX, 1_000_000_001)),
        ((3, 5), (3, 5), (0, 0)),
    ] {
        let actual = make(a).wrapping_sub(make(b));
        // The unchanged C entrypoint only performs by-value unsigned arithmetic.
        let original = unsafe { misc::ecs_time_sub(make(a), make(b)) };
        assert_eq!((original.sec, original.nanosec), expected);
        assert_eq!((actual.sec, actual.nanosec), expected);
    }
}

#[test]
fn shared_polymorphic_header_and_mixin_types_need_no_pointer_cast() {
    use flecs_rs::src::{poly, stage, world};
    let mut m = poly::ecs_mixins_t {
        type_name: std::ptr::null(),
        elems: [1, 2, 3, 4],
    };
    let h = world::ecs_header_t {
        type_0: 1,
        refcount: 2,
        mixins: &mut m,
    };
    let _: &poly::ecs_header_t = &h;
    let _: *mut stage::ecs_mixins_t = h.mixins;
    let _: fn(&world::ecs_world_t) -> &stage::ecs_header_t = |w| &w.hdr;
    assert_eq!(h.refcount, 2);
}

#[test]
fn shared_entity_descriptor_defaults_to_c_initializer_values() {
    use flecs_rs::src::{entity, entity_name, observer};
    let d: observer::ecs_entity_desc_t = entity::ecs_entity_desc_t::default();
    let _: &entity_name::ecs_entity_desc_t = &d;
    assert_eq!((d._canary, d.id, d.parent), (0, 0, 0));
    assert!(!d.use_low_id);
    assert!([d.name, d.sep, d.root_sep, d.symbol].iter().all(|p| p.is_null()));
}

#[test]
fn timestamp_exports_are_safe_to_call_without_changing_c_function_types() {
    use flecs_rs::src::misc::{ecs_time_sub, ecs_time_t, ecs_time_to_double};
    let convert: extern "C" fn(ecs_time_t) -> f64 = ecs_time_to_double;
    let subtract: extern "C" fn(ecs_time_t, ecs_time_t) -> ecs_time_t = ecs_time_sub;
    let t = ecs_time_t { sec: 22, nanosec: 125_000_000 };
    let other = ecs_time_t { sec: 24, nanosec: 250_000_000 };
    assert_eq!(convert(t).to_bits(), 22.125_f64.to_bits());
    let result = subtract(t, other);
    assert_eq!((result.sec, result.nanosec), (u32::MAX - 2, 875_000_000));
}

#[test]
fn shared_dynamic_value_defaults_are_empty_and_require_no_pointer_cast() {
    use flecs_rs::src::{addons::{meta::value, script::expr::visit_eval}, entity};
    let v: value::ecs_value_t = entity::ecs_value_t::default();
    let _: &visit_eval::ecs_value_t = &v;
    assert_eq!(v.type_0, 0);
    assert!(v.ptr.is_null());
}
