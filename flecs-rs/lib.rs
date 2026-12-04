#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![feature(c_variadic)]
#![feature(core_intrinsics)]
#![feature(extern_types)]
#![feature(label_break_value)]
#![feature(raw_ref_op)]

#[macro_use]
extern crate c2rust_bitfields;
extern crate libc;

pub mod src {
    pub mod addons {
        pub mod alerts;
        pub mod app;
        pub mod constraint_traits {
            pub mod constraint_traits;
        } // mod constraint_traits
        pub mod doc;
        pub mod entity_ranges;
        pub mod flecs_cpp;
        pub mod frame;
        pub mod http {
            pub mod http;
        } // mod http
        pub mod journal;
        pub mod json {
            pub mod deserialize;
            pub mod deserialize_value;
            pub mod json;
            pub mod serialize_entity;
            pub mod serialize_field_info;
            pub mod serialize_iter;
            pub mod serialize_iter_result;
            pub mod serialize_iter_result_query;
            pub mod serialize_iter_result_table;
            pub mod serialize_query_info;
            pub mod serialize_type_info;
            pub mod serialize_value;
            pub mod serialize_world;
        } // mod json
        pub mod log;
        pub mod meta {
            pub mod c_utils;
            pub mod cursor;
            pub mod definitions;
            pub mod meta;
            pub mod meta_utils;
            pub mod ptr;
            pub mod rtt_lifecycle;
            pub mod serialize;
            pub mod serializer;
            pub mod type_support {
                pub mod array_ts;
                pub mod enum_ts;
                pub mod map_ts;
                pub mod opaque_ts;
                pub mod primitive_ts;
                pub mod struct_ts;
                pub mod units_ts;
            } // mod type_support
            pub mod value;
        } // mod meta
        pub mod metrics;
        pub mod module;
        pub mod multi_world;
        pub mod os_api_impl {
            pub mod os_api_impl;
        } // mod os_api_impl
        pub mod parser {
            pub mod strutils;
            pub mod tokenizer;
        } // mod parser
        pub mod pipeline {
            pub mod pipeline;
            pub mod worker;
        } // mod pipeline
        pub mod prefab {
            pub mod instantiate;
            pub mod prefab;
            pub mod tree_spawner;
        } // mod prefab
        pub mod query_dsl {
            pub mod parser;
        } // mod query_dsl
        pub mod rest;
        pub mod script {
            pub mod ast;
            pub mod edit;
            pub mod eval {
                pub mod r#async;
                pub mod runtime;
                pub mod visit_collection;
                pub mod visit_enum;
                pub mod visit_eval;
                pub mod visit_for;
                pub mod visit_include;
                pub mod visit_struct;
                pub mod visit_type;
            } // mod eval
            pub mod expr {
                pub mod ast;
                pub mod format;
                pub mod parser;
                pub mod stack;
                pub mod util;
                pub mod visit_eval;
                pub mod visit_fold;
                pub mod visit_free;
                pub mod visit_refs;
                pub mod visit_to_str;
                pub mod visit_type;
            } // mod expr
            pub mod function;
            pub mod functions_builtin;
            pub mod ir {
                pub mod compile;
                pub mod to_str;
                pub mod vm;
            } // mod ir
            pub mod modules {
                pub mod command;
                pub mod command_core;
                pub mod command_diff;
                pub mod command_input;
                pub mod command_script;
                pub mod functions_math;
                pub mod functions_math_perlin;
                pub mod input;
                pub mod platform;
                pub mod typecache;
            } // mod modules
            pub mod parser;
            pub mod reactivity {
                pub mod deps;
                pub mod refs;
                pub mod state;
                pub mod template;
            } // mod reactivity
            pub mod script;
            pub mod serialize;
            pub mod serialize_type;
            pub mod vars;
            pub mod visit_free;
            pub mod visit_to_str;
        } // mod script
        pub mod stats {
            pub mod memory;
            pub mod monitor;
            pub mod pipeline_monitor;
            pub mod stats;
            pub mod system_monitor;
            pub mod world_monitor;
            pub mod world_summary;
        } // mod stats
        pub mod system {
            pub mod system;
        } // mod system
        pub mod timer;
        pub mod units;
    } // mod addons
    pub mod bootstrap;
    pub mod commands;
    pub mod component_actions;
    pub mod datastructures {
        pub mod allocator;
        pub mod bitset;
        pub mod block_allocator;
        pub mod hash;
        pub mod hashmap;
        pub mod map;
        pub mod name_index;
        pub mod sparse;
        pub mod stack_allocator;
        pub mod strbuf;
        pub mod vec;
    } // mod datastructures
    pub mod each;
    pub mod entity;
    pub mod entity_name;
    pub mod id;
    pub mod iter;
    pub mod misc;
    pub mod observable;
    pub mod observer;
    pub mod on_delete;
    pub mod os_api;
    pub mod poly;
    pub mod query {
        pub mod api;
        pub mod cache {
            pub mod cache;
            pub mod cache_iter;
            pub mod change_detection;
            pub mod group;
            pub mod r#match;
            pub mod order_by;
        } // mod cache
        pub mod compiler {
            pub mod compiler;
            pub mod compiler_term;
        } // mod compiler
        pub mod engine {
            pub mod eval;
            pub mod eval_iter;
            pub mod eval_member;
            pub mod eval_pred;
            pub mod eval_sparse;
            pub mod eval_toggle;
            pub mod eval_trav;
            pub mod eval_tree;
            pub mod eval_up;
            pub mod eval_utils;
            pub mod trav_cache;
            pub mod trav_down_cache;
            pub mod trav_up_cache;
            pub mod trivial_iter;
        } // mod engine
        pub mod util;
        pub mod validator;
    } // mod query
    pub mod r#ref;
    pub mod search;
    pub mod stage;
    pub mod storage {
        pub mod component_index;
        pub mod entity_index;
        pub mod non_fragmenting_childof;
        pub mod ordered_children;
        pub mod sparse_storage;
        pub mod table;
        pub mod table_cache;
        pub mod table_graph;
    } // mod storage
    pub mod type_info;
    pub mod world;
} // mod src
