#!/usr/bin/env python3
"""Check bounded IC service designs, with optional source and installed comparisons."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import subprocess
import tomllib

import app_kit
import ic_coverage
import ic_market
from async_delivery import digest, require, validate

REFERENCES = Path(__file__).with_suffix('.toml')
REVIEWED = '659f9006592662c887786851b70459b80c09a83d4467dae143dcabff5aa64d6d'
COMPOSED = 'StopDuringHttp'
# Distinct states, required reachability predicates and deliberately faulty
# variants. An invariant violation must be exactly the one named here.
SERVICES = ('ManagementDesk', 'OutcallDesk', 'GatewayDesk', 'ContextDesk', 'StopDuringHttp',
            'ApiDesk', 'BuilderDesk', 'ClockDesk', 'CertifiedDesk', 'IngressDesk', 'QueryDesk',
            'WakeDesk', 'StableDesk', 'UpgradeDesk', 'ChunkDesk', 'SnapshotDesk', 'ResourceDesk',
            'ProvisionDesk', 'DrawDesk', 'EnvelopeDesk', 'FlexibleDesk', 'KeyDesk', 'VisibilityDesk',
            'ImageDesk', 'FleetDesk')
DESIGNS = {
    'ManagementDesk': (1364, (
        'NeverCancelledBoth', 'NeverSplit', 'NeverReadyWins', 'NeverStoppedLater',
        'NeverStale', 'NeverFunded'), dict(
        ViewerControls='Authority', CancelAsSuccess='Resolution', RefundDeposit='Settlement',
        ImmediateStop='Drained', ExpiryFirst='Resolution', TimeoutRestarts='Resolution')),
    'OutcallDesk': (1422, (
        'NeverTransformed', 'NeverDivergence', 'NeverLate', 'NeverOversize',
        'NeverForged', 'NeverBudget', 'NeverRefund', 'NeverCleanup', 'NeverAgedQuorum'), dict(
        AllowVerb='Admission', FirstShare='Quorum', NoDedup='Once', TrustSingle='Evidence',
        ReleaseTimeout='Evidence', SpendBudget='Credit', EarlyTimeout='TimeoutEligible')),
    'GatewayDesk': (1127, (
        'NeverSameIngress', 'NeverNewIngress', 'NeverLateRetry', 'NeverRevoked', 'NeverConfirmed',
        'NeverBuffered', 'NeverFallback', 'NeverForeign', 'NeverMixed', 'NeverOptOut',
        'NeverExpiredIngress', 'NeverAfterConfirmation', 'NeverReencoded'), dict(
        QueryBody='UpgradeShape', TrustUpgrade='Authorization', PerIngress='Once',
        IgnoreExpiry='Authorization', RepeatIngress='Admission', TrustAccepted='Confirmation',
        TrustVersion='BoundContent', TrustStream='BoundContent', CheckPrefix='BoundContent',
        TrustForeign='BoundContent', IgnoreIngressExpiry='Admission', TrustUnverified='Confirmation',
        CollapseEncoding='Admission')),
    'ContextDesk': (372, (
        'NeverTrapThenReply', 'NeverEarlyReply', 'NeverLateWrite', 'NeverSecondAnswer',
        'NeverLastFailure', 'NeverSilentEnd', 'NeverThird'), dict(
        EarlyFailure='Answer', CancelSiblings='Callbacks', ReplaceAnswer='Answer',
        KeepSend='Callbacks', RefundAgain='Settlement', KeepWrite='Writes')),
    COMPOSED: (20, ('NeverDrained', 'NeverCancelled', 'NeverTrapStop', 'NeverTrapRestart'), dict(
        DropOutstanding='Drains', LoseCancellation='Resolved', BlockResponse='CallbackWrite',
        KeepTrappedWrite='CallbackWrite')),
    'ApiDesk': (2433, (
        'NeverComposite', 'NeverLegacy', 'NeverCleanupTimer', 'NeverQueryPayment', 'NeverTransform'), dict(
        Legacy64='Geometry', CallFromCleanup='Cleanup', CompositePays='Payments', TrustQ='Unresolved',
        AssumeEmpty='Transform')),
    'BuilderDesk': (190, (
        'NeverSecond', 'NeverBusy', 'NeverFunds', 'NeverReplaced', 'NeverUnused',
        'NeverDuplicate', 'NeverRewind', 'NeverForbidden'), dict(
        LosePayment='Budget', CancelFirst='ReturnCode', Eager='OnlyCommitted',
        Ghost='NoGhost', FalseSuccess='ReturnCode', ForgetTimeout='ExactFrame')),
    'CertifiedDesk': (374, (
        'NeverPoll', 'NeverDeferred', 'NeverReconciled', 'NeverDone', 'NeverAbsent', 'NeverPruned',
        'NeverReplay', 'NeverClosed'), dict(
        AnyCanister='Evidence', AnyOrder='Evidence', AnyRequest='Evidence', AnySeason='Evidence',
        AnySubnet='Evidence', ClockAhead='Evidence', ForgetCharge='Uncertain', IgnoreDeadline='Evidence',
        LongAge='Evidence', Nested='Evidence', Replay='Once', SkipSignature='Evidence',
        Splice='Evidence', StatusOnly='Evidence', UndoReject='Uncertain', UnknownAbsent='Uncertain')),
    'IngressDesk': (8882, (
        'NeverDouble', 'NeverPeer', 'NeverBare', 'NeverStale', 'NeverExpiredQueue',
        'NeverRevoked', 'NeverLate', 'NeverPastCutoff', 'NeverRejectedEffect', 'NeverDone',
        'NeverPruned'), dict(
        DoubleAccept='Filter', TrustPeer='Authority', TrustHook='Authority', LateStart='Window',
        TrustEarlierRole='Authority', TrustDeadline='Window', ForgetID='Retention',
        PruneOnExpiry='Retention', ReplayDone='Retention', RetryReject='Knowledge',
        RetryDone='Knowledge', RetryAbsent='Knowledge')),
    'QueryDesk': (42, (
        'NeverPaidReply', 'NeverPaidReject', 'NeverPaidTrap', 'NeverBounded',
        'NeverMinimum', 'NeverEqual', 'NeverOwn', 'NeverSelf',
        'NeverRemoteAbort', 'NeverRemoteCallback', 'NeverSibling', 'NeverSiblingAbort',
        'NeverShortCircuit', 'NeverNested', 'NeverStale', 'NeverRepriced', 'NeverSold'), dict(
        PersistQuery='ChargeRules', SkipBump='ChargeRules', RefundAll='ChargeRules', ClearDeadline='ChargeRules',
        OldMinimum='ChargeRules', DenyEqual='ChargeRules', ChargeSelf='ChargeRules',
        ShareParent='Isolation', CallbackCertificate='Isolation', CatchRemote='Traversal',
        LoseCleanup='Traversal', TrustQuote='CurrentPrice')),
    'WakeDesk': (344, (
        'NeverDelayed', 'NeverTrap', 'NeverReply', 'NeverCancelled', 'NeverLost', 'NeverRepair',
        'NeverRecovery', 'NeverPaid', 'NeverFrozen', 'NeverRecheck', 'NeverAgain', 'NeverZero',
        'NeverHookTrap', 'NeverMissing'), dict(
        DropDue='Active', RecheckQueue='Queued', IgnoreJob='Authorized', PayTwice='Once',
        LoseRepair='Rearm', AllowReply='Atomic', UndoConsumption='Consumed', KeepWrite='Atomic',
        Inclusive='Edge', RepeatHook='Edge', DisableZero='Edge', StickReady='NoHandler')),
    'UpgradeDesk': (152, (
        'NeverKeep', 'NeverReplace', 'NeverSkipped', 'NeverPostRollback', 'NeverPublish',
        'NeverPublic', 'NeverLate', 'NeverBlocked', 'NeverDrained'), dict(
        SkipGuard='Decision', AdminInstalls='Decision', LeakPre='Atomic',
        DropCallback='Outstanding', ResetKeep='Handover', KeepGlobal='NewVersion',
        OldTimer='Timer', OldRoot='Root')),
    'SnapshotDesk': (22, ('NeverReplay', 'NeverExpired', 'NeverTransfer', 'NeverRevoked',
                          'NeverViewer', 'NeverOffSubnet', 'NeverDestinationDenied', 'NeverReplaced', 'NeverKept'), dict(
        NoReceipt='Once', RewindTimer='LocalOnly', RewindVersion='LocalOnly', RewindPeer='LocalOnly',
        SkipExpiry='Once', TrustViewer='CurrentAuthority', IgnoreDestination='CurrentAuthority', DeleteFirst='NoLostBackup')),
    'ChunkDesk': (120, (
        'NeverDuplicate', 'NeverSelf', 'NeverCleared', 'NeverCaptured',
        'NeverPermuted', 'NeverReused', 'NeverRolledBack'), dict(
        GrantTarget='Authority', GrantStore='Authority', CrossSubnet='Authority',
        SortOrder='OrderedBytes', CollapseRepeat='Timing', TrustParts='OrderedBytes',
        IgnoreTrap='Rollback', StaleList='Timing', LiveLookup='Timing', Consume='Storage')),
    'ClockDesk': (1072, (
        'NeverLate', 'NeverReverse', 'NeverAhead', 'NeverWaiting', 'NeverTwo', 'NeverDrained'), dict(
        SenderTime='Deadline', LocalRelease='Finality', TrustPruned='Held', EarlyEvict='Once')),
    'ResourceDesk': (486, (
        'NeverEdge', 'NeverThaw', 'NeverSaved', 'NeverLost', 'NeverZero', 'NeverGov',
        'NeverCallback', 'NeverShortfall', 'NeverRetired', 'NeverSafeRetry', 'NeverReserved', 'NeverCap',
        'NeverGrowth'), dict(
        EraseFrozen='Accounting', SpendMain='Accounting', TrustViewer='Authority',
        Revive='Integrity', KeepBackup='Integrity', ForgetDeleted='Response', DropRefund='Response',
        BlockFrozen='Response', RetryLost='Once', NoCap='Growth', SkipFloor='Growth',
        SpendReserve='Admission', StaleHeap='Growth', CapCallback='Growth')),
    'StableDesk': (180, (
        'NeverRefusal', 'NeverCreditTrap', 'NeverReject', 'NeverQuery', 'NeverZeroEnd',
        'NeverZeroTrap', 'NeverZeroSkip', 'NeverBadRead', 'NeverBadWrite', 'NeverCommitted'), dict(
        HideTrap='Growth', DirtyGrow='Growth', PublishFirst='Publication', WrongSource='RoundTrip',
        SkipEmpty='Bounds', SkipHeap='Bounds', CommitQuery='Durable', RejectRollsBack='Durable',
        RefusalTraps='Durable', IgnoreBudget='Durable', Rewind='Durable')),
    'ProvisionDesk': (236, (
        'NeverLost', 'NeverResolved', 'NeverHeld', 'NeverDelegate', 'NeverJoint', 'NeverDropped',
        'NeverRevoked', 'NeverAtomic', 'NeverLong', 'NeverQueued', 'NeverAdmin', 'NeverDiscard'), dict(
        EmptyDefaults='Created', BlindCreate='OneChild', TrustId='Recorded', AdminSettings='Settings',
        ResetOmitted='Settings', Partial='Settings', StaleAuthority='Revoked', IgnoreQueue='Deletion',
        PayDeleter='Deletion')),
    'DrawDesk': (490, (
        'NeverReordered', 'NeverCollision', 'NeverEnrolled', 'NeverDropped',
        'NeverUnknown', 'NeverLate', 'NeverTrapped', 'NeverBadDecode'), dict(
        UseLatest='Callback', UseBadResult='Callback', LiveRoster='Eligibility',
        KeepTrapped='Callback', SecondCallback='Callback', Redraw='Callback',
        TrustStranger='Prize', PayTwice='Prize')),
    'KeyDesk': (258, (
        'NeverEcdsa', 'NeverBip341', 'NeverEd25519', 'NeverVetKey', 'NeverSwapped',
        'NeverRegranted', 'NeverExpired', 'NeverUnknown', 'NeverError', 'NeverProfiles', 'NeverFull'), dict(
        IgnoreQueue='Eligible', IgnoreFee='Eligible', BadAux='Eligible', ChargeReject='Fees',
        SpecOnly='Profile', TrustPublic='Authority', AnyRecipient='Authority',
        OtherOwner='ExactResult', OtherPath='ExactResult', OtherInput='ExactResult',
        DropAux='ExactResult', WrongRecipient='ExactResult', Unchecked='ExactResult',
        IgnoreEpoch='CurrentGrant', IgnoreExpiry='CurrentGrant', RejectAsAbsent='Uncertainty')),
    'EnvelopeDesk': (94, (
        'NeverDelegated', 'NeverQuery', 'NeverReplicated', 'NeverAnonymous',
        'NeverForeign', 'NeverTarget', 'NeverRevoked', 'NeverExpiredPermit', 'NeverPeer'), dict(
        SkipBinding='Validation', FinalLink='Validation', OldTime='Validation',
        AnyIssuer='Publication', AnyClaim='Publication', SkipRevocation='Publication',
        OldPermit='Publication', CarryClaim='PeerIsolation')),
    'FlexibleDesk': (126, (
        'NeverFire', 'NeverEmptyProof', 'NeverDisagree', 'NeverDuplicate',
        'NeverExtra', 'NeverExhausted', 'NeverTooLarge', 'NeverLate', 'NeverSettled',
        'NeverUnreadableEffect', 'NeverUnreadableReceipt'), dict(
        LooseMethod='Admission', Legacy='Admission', RepeatSigner='Evidence',
        InclusiveTimeout='Evidence', NoShare='Evidence', EarlySize='Evidence',
        EarlySpend='Evidence', DropExtra='Sampling', RejectError='Errors',
        Merge='Sampling', Consensus='Sampling', Labelled='Sampling', Leak='Accounting',
        TrustEmpty='Settlement', DecodeAsPreflight='DecodeSafety')),
    'VisibilityDesk': (202, (
        'NeverHidden', 'NeverViewer', 'NeverEnvironment', 'NeverCloud', 'NeverPath',
        'NeverDisabled', 'NeverTrapped', 'NeverQuery', 'NeverLocal', 'NeverCopy'), dict(
        StatusIsLogs='Viewers', HideInfo='Information', SelfPrivate='Metadata',
        HideEnvironment='Status', ConflatePath='Metadata', SkipLocality='Status',
        DebugSecret='Privacy', TrapSecret='Privacy', DropTrap='Persistence',
        CommitRejectLost='Commit', LogLocal='Persistence', ForgetReader='Revocation',
        TailPage='Paging')),
    'ImageDesk': (46, (
        'NeverPartial', 'NeverComplete', 'NeverOmitted', 'NeverCleared', 'NeverStale', 'NeverLow',
        'NeverRefresh', 'NeverInvalid', 'NeverMissing', 'NeverInspect', 'NeverSlices'), dict(
        KeepOld='Replacement', NoValidation='Validation', BadHook='Validation',
        SkipRefresh='Schedule', IgnoreTimer='Schedule', ResetOmitted='Schedule', Unseal='Frozen',
        GrantReader='Rights', Leak='Rights', EditTaken='Rights', Wrap='Ranges', TrustHeap='Once',
        StaleCheck='Once')),
    'FleetDesk': (79, (
        'NeverLocal', 'NeverRemote', 'NeverOnlyController', 'NeverTruncated', 'NeverEmpty',
        'NeverRefund', 'NeverOld', 'NeverGranted', 'NeverBusy', 'NeverRevoked'), dict(
        ForeignComposite='Access', IgnoreDecode='Access', Misroute='Access', PublicStatus='Access',
        ListAsController='Access', ForgetHeight='Route', CompareAcross='Route', AttachLiveBytes='Lag',
        TreeAsNet='Refund', Truncate='Lag', Exclusive='Samples', Running='Samples', BridgeGap='Samples',
        FillGap='Roster', HalfOpen='Roster', RelyOnCounter='Lease', TrustRegistry='Lease')),
}


def cases(module, files):
    _, witnesses, controls = DESIGNS[module]
    cfg = files[module + '.cfg'].decode()
    source = files[module + '.tla'].decode()
    invariants, properties = app_kit.configuration(cfg)
    require(not properties and cfg.count('Fault = "None"') == 1
            and set(controls.values()) <= set(invariants)
            and tuple(re.findall(r'^(Never\w+) ==', source, re.M)) == witnesses
            and set(re.findall(r'Fault [=#] "(\w+)"', source)) == controls.keys(),
            f'Changed {module} safety properties, witnesses or controls')
    observation = 'Trace' if module in PROBES else 'Matrix' if module == 'ApiDesk' else None
    safety = cfg
    if observation:
        require(re.search(rf'^{observation} ==', source, re.M), f'Missing {module} projection')
        safety += f'\nINVARIANT {observation}\n'
    yield 'Safety', safety, None
    for name in witnesses:
        yield name, cfg + f'\nINVARIANT {name}\n', name
    for name, law in controls.items():
        yield name, cfg.replace('Fault = "None"', f'Fault = "{name}"'), law


def audit_source():
    files, jar_hash = app_kit.audit_source('ic')
    ic_market.audit(files)
    require(DESIGNS.keys() == set(SERVICES) and PROBES.keys() <= DESIGNS.keys()
            and ic_coverage.PROJECTED.keys() <= DESIGNS.keys(), 'Missing IC service example')
    ic_coverage.methods()
    for module in DESIGNS:
        list(cases(module, files))
    require(digest(REFERENCES.read_bytes()) == REVIEWED, 'Review and pin IC service references')
    return files, jar_hash, app_kit.tool_hashes('ic')


def verify_sources(roots):
    """Compare only explicitly supplied source trees. Never imply replica conformance."""
    refs = tomllib.loads(REFERENCES.read_text())
    checked = {}
    for group, directory in roots.items():
        if directory is not None:
            for name, sha in refs[group]['sha256'].items():
                require(digest((directory / name).read_bytes()) == sha,
                        f'{group} source changed at {name}')
            checked[group] = len(refs[group]['sha256'])
    return checked


def projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if not line.startswith('<<"DESK"'):
            continue
        match = re.fullmatch(r'<<"DESK", (TRUE|FALSE), (TRUE|FALSE), "(running|stopping)", '
                             r'"(running|stopped)", ([12])>>', line)
        require(match, 'Malformed service observation')
        rows.append(dict(cancel=match[1] == 'TRUE', trap=match[2] == 'TRUE',
                         during=match[3], after=match[4], marker=int(match[5])))
    require(len(rows) == len({(r['cancel'], r['trap']) for r in rows}) == 4,
            'Missing or duplicate stop/callback projection')
    return rows


def gateway_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"POST"'):
            match = re.fullmatch(r'<<"POST", ([12]), (\d+), (\d+)>>', line)
            require(match, 'Malformed gateway observation')
            rows.append(dict(updates=int(match[1]), effects=int(match[2]), received='claim=' + match[3]))
    require(len(rows) == 2 and {r['updates'] for r in rows} == {1, 2}, 'Missing POST projection')
    return rows


def ingress_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"INGRESS"'):
            match = re.fullmatch(r'<<"INGRESS", "(\w+)", (TRUE|FALSE), (TRUE|FALSE)>>', line)
            require(match, 'Malformed ingress observation')
            rows.append(dict(step=match[1], entered=match[2] == 'TRUE', published=match[3] == 'TRUE'))
    expected = {'silent', 'twice', 'trap', 'peer', 'reply', 'reject', 'callbackTrap'}
    require(len(rows) == len(expected) and {r['step'] for r in rows} == expected,
            'Missing or duplicate ingress projection')
    return rows


def query_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"RQ"'):
            match = re.fullmatch(r'<<"RQ", "(reply|reject|trap|bounded|equal|under|own)", ([045]), (6|10), ([01]), '
                                 r'(TRUE|FALSE), (TRUE|FALSE)>>', line)
            require(match, 'Malformed replicated query projection')
            rows.append(dict(step=match[1], code=int(match[2]), refund=int(match[3]) * 1_000_000_000,
                             marker=int(match[4]), bumped=match[5] == 'TRUE', bounded=match[6] == 'TRUE'))
        elif line.startswith('<<"CQ"'):
            match = re.fullmatch(r'<<"CQ", "(self|peer|remote|sibling|via)", (\d+), (TRUE|FALSE), (\d+), '
                                 r'(TRUE|FALSE), (TRUE|FALSE), (TRUE|FALSE)>>', line)
            require(match, 'Malformed composite query projection')
            rows.append(dict(step=match[1], parent=int(match[2]), rootCert=match[3] == 'TRUE',
                             child=int(match[4]), childCert=match[5] == 'TRUE', callbackCert=match[6] == 'TRUE',
                             rejected=match[7] == 'TRUE'))
    require(len(rows) == len({row['step'] for row in rows}) == 12,
            'Missing or duplicate query projection')
    blank = dict.fromkeys(('code', 'refund', 'marker', 'bumped', 'bounded', 'parent', 'rootCert',
                           'child', 'childCert', 'callbackCert', 'rejected'))
    return [blank | row for row in rows]


def wake_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"WAKE"'):
            match = re.fullmatch(r'<<"WAKE", "(settle|cancel|lost|repair|trap|reply|paid)", '
                                 r'([019]), ([12]), ([01]), ([09])>>', line)
            require(match, 'Malformed timer projection')
            rows.append(dict(step=match[1], due=int(match[2]), runs=int(match[3]),
                             effects=int(match[4]), hooks=None, armed=int(match[5])))
        elif line.startswith('<<"LOW"'):
            match = re.fullmatch(r'<<"LOW", "(equal|low|still|clear|again|reset|zero)", ([0123])>>', line)
            require(match, 'Malformed memory hook projection')
            rows.append(dict(step=match[1], due=None, runs=None, effects=None, hooks=int(match[2]), armed=None))
    require(len(rows) == len({row['step'] for row in rows}) == 14,
            'Missing or duplicate task projection')
    return rows


def upgrade_projections(transcript):
    rows = []
    fields = ('heap', 'stable', 'pre', 'post', 'version', 'timer', 'certified', 'generation')
    for line in transcript.splitlines():
        if line.startswith('<<"UPGRADE"'):
            match = re.fullmatch(r'<<"UPGRADE", "([a-zA-Z]+)", (TRUE|FALSE)' + r', (\d+)' * len(fields) + '>>', line)
            require(match, 'Malformed install_code observation')
            rows.append(dict(step=match[1], ok=match[2] == 'TRUE',
                             **dict(zip(fields, map(int, match.groups()[2:]), strict=True))))
    require(len(rows) == 15 and {r['step'] for r in rows} == {
        'keep', 'replace', 'skipped', 'publish', 'reinstall', 'public',
        'preTrap', 'postTrap', 'startTrap', 'omitted', 'noMarker', 'larger',
        'lateKeep', 'lateReinstall', 'lateGuard'},
        'Missing or duplicate install_code projection')
    return rows


def snapshot_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"BACKUP"'):
            match = re.fullmatch(r'<<"BACKUP", "(\w+)", ([01]), ([01]), ([34]), ([012]), ([01])>>', line)
            require(match, 'Malformed snapshot projection')
            rows.append(dict(step=match[1], heap=int(match[2]), stable=int(match[3]), timer=int(match[4]),
                             calls=int(match[5]), effects=int(match[6])))
    require(len(rows) == 4 and {r['step'] for r in rows} == {'pending', 'paid', 'restored', 'replayed'},
            'Missing or duplicate snapshot projection')
    return rows


def image_projections(transcript):
    rows = []
    for line in transcript.splitlines():
        if line.startswith('<<"IMAGE"'):
            match = re.fullmatch(r'<<"IMAGE", "(partial|complete|omitted)", ([01]), ([01]), ([34])>>', line)
            require(match, 'Malformed uploaded image projection')
            rows.append(dict(step=match[1], heap=int(match[2]), stable=int(match[3]), timer=int(match[4])))
    require(len(rows) == len({row['step'] for row in rows}) == 3,
            'Missing or duplicate uploaded image projection')
    return rows


PROBES = {
    'ImageDesk': ('ic-image', image_projections),
    COMPOSED: ('ic-services', projections),
    'GatewayDesk': ('ic-gateway', gateway_projections),
    'IngressDesk': ('ic-ingress', ingress_projections),
    'UpgradeDesk': ('ic-upgrade-model', upgrade_projections),
    'QueryDesk': ('ic-queries', query_projections),
    'WakeDesk': ('ic-wake', wake_projections),
    'SnapshotDesk': ('ic-snapshot', snapshot_projections),
}


def compare(expected, observed):
    require(expected and all(row.keys() == expected[0].keys() for row in expected)
            and isinstance(observed, list) and len(observed) == len(expected)
            and all(isinstance(row, dict) and expected[0].keys() <= row.keys() for row in observed),
            'Missing installed schedules')
    # JSON serialization distinguishes true from 1. Compare complete rows,
    # independent of the order TLC explored the schedules.
    def canonical(rows):
        return sorted(json.dumps(r, sort_keys=True) for r in rows)
    selected = [{k: row[k] for k in expected[0]} for row in observed]
    require(canonical(expected) == canonical(selected), 'Installed observation differs from TLC')


def installed(binary, out, module, expected):
    root = Path(__file__).resolve().parents[2] / 'tests/pocketic' / PROBES[module][0]
    sources = dict(serverSha256=binary, watSha256=root / 'desk.wat', runnerSha256=root / 'run.mjs',
                   sessionSha256=root.parent / 'session.mjs')
    before = {name: digest(path.read_bytes()) for name, path in sources.items()}
    path = out / 'installed.json'
    subprocess.run(['node', sources['runnerSha256'], binary, path], check=True, timeout=180)
    body = path.read_bytes()
    report = json.loads(body)
    require(all(report[k] == before[k] for k in ('serverSha256', 'watSha256'))
            and all(before[k] == digest(p.read_bytes()) for k, p in sources.items()),
            'PocketIC or application probe changed')
    compare(expected, report['observations'])
    print(f'Matched {len(expected)} installed {module} observations', flush=True)
    return dict(matched=len(expected), receiptSha256=digest(body), wasmSha256=report['wasmSha256'], **before)


def run(jar, out, roots, binary=None, jobs=1, selected=()):
    available = PROBES if binary else DESIGNS
    require(jobs > 0 and len(set(selected)) == len(selected) and set(selected) <= available.keys(),
            'Expected positive concurrency and distinct designs available in this mode')
    modules = list(selected or available)
    snapshot = audit_source()
    files, pin, tools = snapshot
    require(digest(jar.read_bytes()) == pin, 'Wrong TLC jar')
    checked = verify_sources(roots)
    pins = tomllib.loads(REFERENCES.read_text())['coverage']
    ic_coverage.review(roots, pins)
    out.mkdir(parents=True, exist_ok=False)
    report = dict(schema=1, status='bounded', importable=False, scope='Finite IC service designs only',
                  checkedSourceFiles=checked, jarSha256=pin, toolSha256=tools,
                  sourceSha256={k: digest(v) for k, v in files.items()}, results=[], projections={})
    report['designs'] = modules
    report['managementInventory'] = dict(projections=ic_coverage.PROJECTED, open=ic_coverage.OPEN)

    def search(module):
        folder = out / module
        folder.mkdir()
        sources = {name: data for name, data in files.items() if name.endswith('.tla')}
        results, projection = [], None
        for name, settings, violation in cases(module, files):
            code, log = app_kit.execute(jar, folder, sources, module, name, settings)
            row = validate(name, violation, code, log)
            require('Finished in ' in log, f'{module}/{name}: truncated TLC output')
            if not violation:
                require(row['distinctStates'] == DESIGNS[module][0], f'{module}: state census changed')
                if module in PROBES:
                    projection = PROBES[module][1](log)
                elif module == 'ApiDesk':
                    projection = ic_coverage.matrix(log, pins)
            outcome = 'bounded' if not violation else 'witness' if name == violation else 'control'
            results.append(dict(row, module=module, outcome=outcome, configSha256=digest(settings.encode())))
            print(f"{module}/{name}: {outcome}, {row['distinctStates']} distinct states", flush=True)
        return module, results, projection

    with ThreadPoolExecutor(max_workers=min(jobs, len(modules))) as pool:
        for module, results, projection in pool.map(search, modules):
            report['results'].extend(results)
            if projection is not None:
                report['projections'][module] = projection
    if binary:
        report['installed'] = {m: installed(binary, out / m, m, report['projections'][m]) for m in modules}
    require(snapshot == audit_source() and digest(jar.read_bytes()) == pin and checked == verify_sources(roots),
            'Design, source or verifier changed during execution')
    (out / 'summary.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jar', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--pocket-ic', type=Path, help='Run designs with installed PocketIC comparisons')
    parser.add_argument('--design', action='append', choices=DESIGNS, default=[],
                        help='Limit this run to the chosen example. Repeat to combine examples.')
    parser.add_argument('--jobs', type=int, default=1, help='Number of independent TLC processes')
    for group in ('replica', 'spec', 'gateway', 'protocol'):
        parser.add_argument('--' + group, type=Path, help=f'Compare the reviewed {group} files with this source root')
    args = parser.parse_args()
    roots = {group: getattr(args, group) for group in ('replica', 'spec', 'gateway', 'protocol')}
    try:
        run(args.jar.resolve(), args.output.resolve(), roots, args.pocket_ic and args.pocket_ic.resolve(),
            args.jobs, args.design)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.exit(1, f'IC services check failed: {error}. See {args.output}\n')
