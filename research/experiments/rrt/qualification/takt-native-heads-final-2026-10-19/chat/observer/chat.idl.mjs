export const idlFactory = ({ IDL }) => {
  const Vec = IDL.Rec();
  const ChannelInput = IDL.Record({ 'id' : IDL.Nat });
  const Outcome = IDL.Variant({ 'ok' : IDL.Nat, 'err' : IDL.Text });
  const MemberInput = IDL.Record({
    'principal' : IDL.Principal,
    'user' : IDL.Nat,
    'channel' : IDL.Nat,
  });
  const UserInput = IDL.Record({ 'id' : IDL.Nat, 'principal' : IDL.Principal });
  const TransactionRange = IDL.Record({
    'start' : IDL.Nat,
    'length' : IDL.Nat,
  });
  const Block = IDL.Record({
    'phash' : IDL.Opt(IDL.Vec(IDL.Nat8)),
    'payload' : IDL.Vec(IDL.Nat8),
  });
  const ServiceBlock = IDL.Record({ 'id' : IDL.Nat, 'block' : Block });
  Vec.fill(
    IDL.Vec(
      IDL.Record({
        'args' : IDL.Vec(IDL.Record({ 'start' : IDL.Nat, 'length' : IDL.Nat })),
        'chain' : IDL.Nat8,
        'callback' : IDL.Func(
            [
              IDL.Vec(IDL.Record({ 'start' : IDL.Nat, 'length' : IDL.Nat })),
              IDL.Opt(IDL.Nat8),
            ],
            [
              IDL.Variant({
                'Ok' : IDL.Record({
                  'chain' : IDL.Nat8,
                  'log_length' : IDL.Nat,
                  'blocks' : IDL.Vec(
                    IDL.Record({
                      'id' : IDL.Nat,
                      'block' : IDL.Record({
                        'phash' : IDL.Opt(IDL.Vec(IDL.Nat8)),
                        'payload' : IDL.Vec(IDL.Nat8),
                      }),
                    })
                  ),
                  'archived_blocks' : Vec,
                }),
                'Err' : IDL.Variant({ 'UnknownChain' : IDL.Nat8 }),
              }),
            ],
            ['query'],
          ),
      })
    )
  );
  const GetBlocksResult = IDL.Record({
    'chain' : IDL.Nat8,
    'log_length' : IDL.Nat,
    'blocks' : IDL.Vec(ServiceBlock),
    'archived_blocks' : Vec,
  });
  const ChainError = IDL.Variant({ 'UnknownChain' : IDL.Nat8 });
  const Result = IDL.Variant({ 'Ok' : GetBlocksResult, 'Err' : ChainError });
  const ArchivedBlocks = IDL.Record({
    'args' : IDL.Vec(TransactionRange),
    'chain' : IDL.Nat8,
    'callback' : IDL.Func(
        [IDL.Vec(TransactionRange), IDL.Opt(IDL.Nat8)],
        [Result],
        ['query'],
      ),
  });
  const GetBlocksResult_1 = IDL.Record({
    'chain' : IDL.Nat8,
    'log_length' : IDL.Nat,
    'blocks' : IDL.Vec(ServiceBlock),
    'archived_blocks' : IDL.Vec(ArchivedBlocks),
  });
  const Result_1 = IDL.Variant({
    'Ok' : GetBlocksResult_1,
    'Err' : ChainError,
  });
  const GetChainInfoArgs = IDL.Record({ 'from' : IDL.Opt(IDL.Principal) });
  const ChainSettings = IDL.Record({
    'maxRecordsToArchive' : IDL.Nat,
    'maxTransactionBytes' : IDL.Nat,
    'archiveAfterSeconds' : IDL.Opt(IDL.Nat),
    'maxActiveBytes' : IDL.Opt(IDL.Nat),
    'maxLocalPayloadBytes' : IDL.Nat,
    'settleToRecords' : IDL.Nat,
    'archiveDelayNanos' : IDL.Nat,
    'archiveEnabled' : IDL.Bool,
    'archiveDelaySeconds' : IDL.Nat,
    'settleToBytes' : IDL.Opt(IDL.Nat),
    'maxLocalRecords' : IDL.Nat,
    'maxActiveRecords' : IDL.Nat,
    'archiveAfterNanos' : IDL.Opt(IDL.Nat),
    'recordTransactions' : IDL.Bool,
  });
  const ChainMetadata = IDL.Record({
    'id' : IDL.Nat8,
    'name' : IDL.Text,
    'description' : IDL.Text,
    'settings' : ChainSettings,
  });
  const ArchiveInfo = IDL.Record({
    'end' : IDL.Nat,
    'canister_id' : IDL.Principal,
    'start' : IDL.Nat,
  });
  const Format = IDL.Record({
    'block_hash' : IDL.Text,
    'version' : IDL.Nat,
    'payload_encoding' : IDL.Text,
    'payload_profile' : IDL.Text,
  });
  const ChainInfo = IDL.Record({
    'local_records' : IDL.Nat,
    'local_bytes' : IDL.Nat,
    'chain' : ChainMetadata,
    'first_index' : IDL.Nat,
    'next_archive' : IDL.Opt(IDL.Principal),
    'log_length' : IDL.Nat,
    'chains' : IDL.Vec(ChainMetadata),
    'archives' : IDL.Vec(ArchiveInfo),
    'format' : Format,
  });
  const Result_2 = IDL.Variant({ 'Ok' : ChainInfo, 'Err' : ChainError });
  const Tip = IDL.Variant({
    'Tip' : IDL.Record({ 'hash' : IDL.Vec(IDL.Nat8), 'index' : IDL.Nat }),
    'Empty' : IDL.Null,
    'Unrecorded' : IDL.Null,
  });
  const CertifiedTip = IDL.Record({ 'tip' : Tip, 'chain' : IDL.Nat8 });
  const DataCertificate = IDL.Record({
    'certificate' : IDL.Vec(IDL.Nat8),
    'tips' : IDL.Vec(CertifiedTip),
    'hash_tree' : IDL.Vec(IDL.Nat8),
  });
  const Result_3 = IDL.Variant({
    'Ok' : IDL.Opt(DataCertificate),
    'Err' : ChainError,
  });
  const Message = IDL.Record({
    'body' : IDL.Vec(IDL.Nat8),
    'sender' : IDL.Nat,
    'target' : IDL.Nat,
    'nonce' : IDL.Nat,
    'timestamp' : IDL.Int,
    'committedAt' : IDL.Int,
    'sequence' : IDL.Nat,
  });
  const Origin = IDL.Record({
    'issuer' : IDL.Principal,
    'operation' : IDL.Vec(IDL.Nat8),
    'caller' : IDL.Principal,
  });
  const Outcome_1 = IDL.Variant({
    'Reply' : IDL.Vec(IDL.Nat8),
    'Expired' : IDL.Null,
  });
  const Payload = IDL.Variant({
    'Event' : IDL.Record({ 'id' : IDL.Nat, 'body' : IDL.Vec(IDL.Nat8) }),
    'Request' : IDL.Record({
      'id' : IDL.Nat,
      'expiresAt' : IDL.Opt(IDL.Int),
      'body' : IDL.Vec(IDL.Nat8),
      'route' : IDL.Text,
    }),
    'Notify' : IDL.Record({ 'body' : IDL.Vec(IDL.Nat8), 'route' : IDL.Text }),
    'Response' : IDL.Record({
      'id' : IDL.Nat,
      'outcome' : Outcome_1,
      'route' : IDL.Text,
    }),
  });
  const Frame = IDL.Record({
    'origin' : Origin,
    'sequence' : IDL.Nat,
    'payload' : Payload,
    'requiredReader' : IDL.Nat,
  });
  const Priority = IDL.Variant({
    'Interactive' : IDL.Null,
    'Maintenance' : IDL.Null,
    'Control' : IDL.Null,
  });
  const Segment = IDL.Record({
    'frames' : IDL.Vec(Frame),
    'priority' : Priority,
  });
  const Batch = IDL.Record({
    'segments' : IDL.Vec(Segment),
    'version' : IDL.Nat,
  });
  const Rejection = IDL.Variant({
    'TooLarge' : IDL.Null,
    'Version' : IDL.Null,
    'Unauthorized' : IDL.Null,
  });
  const Prefix = IDL.Record({ 'priority' : Priority, 'accepted' : IDL.Nat });
  const Acknowledgement = IDL.Variant({
    'Rejected' : Rejection,
    'Accepted' : IDL.Vec(Prefix),
  });
  const CreationReconciliationError = IDL.Variant({
    'KnownCanister' : IDL.Principal,
    'InFlight' : IDL.Null,
    'NotRunning' : IDL.Null,
    'NotPending' : IDL.Null,
  });
  const Result_4 = IDL.Variant({
    'Ok' : IDL.Null,
    'Err' : CreationReconciliationError,
  });
  const SendInput = IDL.Record({
    'body' : IDL.Vec(IDL.Nat8),
    'sender' : IDL.Nat,
    'target' : IDL.Nat,
    'nonce' : IDL.Nat,
  });
  const Scheduler = IDL.Record({
    'instructionYields' : IDL.Nat,
    'turns' : IDL.Nat,
    'permits' : IDL.Nat,
    'steps' : IDL.Nat,
    'drivers' : IDL.Nat,
    'immediateArmed' : IDL.Nat,
    'callbackUnits' : IDL.Nat,
    'ready' : IDL.Nat,
  });
  const Workflow = IDL.Record({
    'admitted' : IDL.Nat,
    'completed' : IDL.Nat,
    'attempts' : IDL.Nat,
    'entered' : IDL.Nat,
    'failedExecutions' : IDL.Nat,
    'failed' : IDL.Nat,
    'succeeded' : IDL.Nat,
  });
  const TransportMetrics = IDL.Record({
    'sentNotifications' : IDL.Nat,
    'sentRequests' : IDL.Nat,
    'processedNotifications' : IDL.Nat,
    'callFailures' : IDL.Nat,
    'acceptedFrames' : IDL.Nat,
    'sentResults' : IDL.Nat,
    'processedRequests' : IDL.Nat,
    'acknowledgements' : IDL.Nat,
    'receivedBatches' : IDL.Nat,
    'duplicateFrames' : IDL.Nat,
    'sentEvents' : IDL.Nat,
    'sentBatches' : IDL.Nat,
  });
  const Transport = IDL.Record({
    'completions' : IDL.Nat,
    'incoming' : IDL.Nat,
    'peakActiveCalls' : IDL.Nat,
    'activeCalls' : IDL.Nat,
    'outgoing' : IDL.Nat,
  });
  const Latency = IDL.Record({
    'maxNanos' : IDL.Nat,
    'count' : IDL.Nat,
    'sumNanos' : IDL.Nat,
    'buckets' : IDL.Vec(IDL.Nat),
  });
  const Stats = IDL.Record({
    'scheduler' : Scheduler,
    'workflow' : Workflow,
    'pending' : IDL.Nat,
    'metrics' : TransportMetrics,
    'admitted' : IDL.Nat,
    'transport' : Transport,
    'evicted' : IDL.Nat,
    'completed' : IDL.Nat,
    'directCopies' : IDL.Nat,
    'latency' : Latency,
    'channels' : IDL.Nat,
    'users' : IDL.Nat,
    'channelMessages' : IDL.Nat,
    'rejected' : IDL.Nat,
    'directMessages' : IDL.Nat,
    'retainedMessages' : IDL.Nat,
    'failed' : IDL.Nat,
    'memberships' : IDL.Nat,
  });
  const WindowInfo = IDL.Record({
    'members' : IDL.Nat,
    'next' : IDL.Nat,
    'retained' : IDL.Nat,
  });
  const WorkflowStatus = IDL.Variant({
    'Missing' : IDL.Null,
    'Failed' : IDL.Text,
    'Done' : IDL.Record({ 'target' : IDL.Nat, 'sequence' : IDL.Nat }),
    'Pending' : IDL.Null,
  });
  return IDL.Service({
    'admin_configure' : IDL.Func([IDL.Vec(IDL.Principal)], [IDL.Bool], []),
    'admin_populate_channels' : IDL.Func(
        [IDL.Vec(ChannelInput)],
        [Outcome],
        [],
      ),
    'admin_populate_memberships' : IDL.Func(
        [IDL.Vec(MemberInput)],
        [Outcome],
        [],
      ),
    'admin_populate_users' : IDL.Func([IDL.Vec(UserInput)], [Outcome], []),
    'benchmark_message_instructions' : IDL.Func(
        [],
        [IDL.Vec(IDL.Nat64)],
        ['query'],
      ),
    'get_blocks' : IDL.Func(
        [IDL.Vec(TransactionRange), IDL.Opt(IDL.Nat8)],
        [Result_1],
        ['query'],
      ),
    'get_chain_info' : IDL.Func(
        [GetChainInfoArgs, IDL.Opt(IDL.Nat8)],
        [Result_2],
        ['query'],
      ),
    'get_format' : IDL.Func([], [Format], ['query']),
    'get_tip_certificate' : IDL.Func(
        [IDL.Opt(IDL.Nat8)],
        [Result_3],
        ['query'],
      ),
    'history' : IDL.Func(
        [IDL.Nat, IDL.Nat, IDL.Nat],
        [IDL.Vec(Message)],
        ['query'],
      ),
    'membership' : IDL.Func([IDL.Nat, IDL.Nat], [IDL.Bool], ['query']),
    'reactor_receive' : IDL.Func([Batch], [Acknowledgement], []),
    'reactor_turn' : IDL.Func([], [IDL.Bool], []),
    'rechain_maintenance_error' : IDL.Func([], [IDL.Opt(IDL.Text)], ['query']),
    'rechain_reconcile_no_archive_created' : IDL.Func([], [Result_4], []),
    'rechain_retry_maintenance' : IDL.Func([], [], []),
    'send' : IDL.Func([SendInput], [Outcome], []),
    'stats' : IDL.Func([], [Stats], ['query']),
    'window_info' : IDL.Func([IDL.Nat], [WindowInfo], ['query']),
    'workflow_status' : IDL.Func([IDL.Nat], [WorkflowStatus], ['query']),
  });
};
export const init = ({ IDL }) => {
  return [IDL.Principal, IDL.Nat, IDL.Nat64, IDL.Nat, IDL.Nat, IDL.Nat];
};
