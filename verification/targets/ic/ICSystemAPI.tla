--------------------------- MODULE ICSystemAPI ----------------------------
EXTENDS TLC

\* Context and pointer-width filter for the pinned System API import table.
\* "listed" alone says nothing about arguments, stable memory, call state,
\* resource limits, or whether the operation itself succeeds.
Contexts == {"s","I","G","U","RQ","NRQ","TQ","CQ","Ry","Rt","CRy","CRt","C","CC","F","T"}
Legacy == {"msg_cycles_available","msg_cycles_refunded","msg_cycles_accept",
           "canister_cycle_balance","call_cycles_add","stable_size","stable_grow",
           "stable_write","stable_read"}
LOCAL Row(names, modes) == [names |-> names, modes |-> modes]
LOCAL Rows == {
    Row({"msg_arg_data_size","msg_arg_data_copy"}, {"I","U","RQ","NRQ","TQ","CQ","Ry","CRy","F"}),
    Row({"msg_caller_size","msg_caller_copy","canister_self_size","canister_self_copy",
         "canister_cycle_balance","canister_cycle_balance128","canister_liquid_cycle_balance128",
         "canister_status","canister_version","subnet_self_size","subnet_self_copy",
         "subnet_self_node_count","data_certificate_present","time","env_var_count",
         "env_var_name_size","env_var_name_copy","env_var_name_exists","env_var_value_size",
         "env_var_value_copy"}, Contexts \ {"s"}),
    Row({"msg_caller_info_data_size","msg_caller_info_data_copy",
         "msg_caller_info_signer_size","msg_caller_info_signer_copy"},
         {"U","RQ","NRQ","CQ","Ry","Rt","CRy","CRt","C","CC","F"}),
    Row({"msg_reject_code"}, {"Ry","Rt","CRy","CRt","C"}),
    Row({"msg_reject_msg_size","msg_reject_msg_copy"}, {"Rt","CRt"}),
    Row({"msg_deadline"}, {"U","CQ","Ry","Rt","CRy","CRt"}),
    Row({"msg_reply_data_append","msg_reply","msg_reject"}, {"U","RQ","NRQ","TQ","CQ","Ry","Rt","CRy","CRt"}),
    Row({"msg_cycles_available","msg_cycles_available128","msg_cycles_accept","msg_cycles_accept128"},
         {"U","RQ","Rt","Ry"}),
    Row({"msg_cycles_refunded","msg_cycles_refunded128"}, {"Rt","Ry"}),
    Row({"cycles_burn128","root_key_size","root_key_copy"}, {"I","G","U","RQ","Ry","Rt","C","T"}),
    Row({"msg_method_name_size","msg_method_name_copy","accept_message"}, {"F"}),
    Row({"call_new","call_on_cleanup","call_data_append","call_with_best_effort_response","call_perform"},
         {"U","CQ","Ry","Rt","CRy","CRt","T"}),
    Row({"call_cycles_add","call_cycles_add128"}, {"U","Ry","Rt","T"}),
    Row({"stable64_size","stable64_grow","stable64_write","stable64_read",
         "stable_size","stable_grow","stable_write","stable_read","performance_counter",
         "is_controller","in_replicated_execution","cost_call","cost_create_canister",
         "cost_http_request","cost_http_request_v2","cost_sign_with_ecdsa","cost_sign_with_schnorr",
         "cost_vetkd_derive_key","debug_print","trap"}, Contexts),
    Row({"certified_data_set"}, {"I","G","U","Ry","Rt","T"}),
    Row({"data_certificate_size","data_certificate_copy"}, {"NRQ","CQ"}),
    Row({"global_timer_set"}, {"I","G","U","Ry","Rt","C","T"})
}
Imports == UNION {r.names : r \in Rows}
\* The table uses an undefined Q only for msg_deadline. Do not silently
\* expand it to all query modes. Model a specific implementation separately.
Access(name, mode, width) ==
    LET rows == {r \in Rows : name \in r.names}
    IN IF ~Assert(mode \in Contexts /\ width \in {32,64} /\ name \in Imports,
                  "Unknown ic0 import, context or Wasm pointer width") THEN "invalid"
       ELSE IF width = 64 /\ name \in Legacy THEN "absent"
       ELSE IF name = "msg_deadline" /\ mode \in {"RQ","NRQ","TQ"} THEN "ambiguous"
       ELSE IF \E r \in rows : mode \in r.modes THEN "listed" ELSE "trap"
Listed(name, mode, width) == Access(name, mode, width) = "listed"

\* Management caller in a Wasm32 HTTPS transform. "empty" means size
\* zero and a successful zero-length copy at offset zero. The replica
\* observation does not broaden the portable import table.
CallerInfo == {"msg_caller_info_data_size","msg_caller_info_data_copy",
               "msg_caller_info_signer_size","msg_caller_info_signer_copy"}
TransformInfo(profile, name) ==
    IF Assert(profile \in {"Spec","Replica"} /\ name \in CallerInfo,
              "Expected a transform caller-info operation")
    THEN IF profile = "Replica" THEN "empty" ELSE Access(name, "TQ", 32)
    ELSE "invalid"
==========================================================================
