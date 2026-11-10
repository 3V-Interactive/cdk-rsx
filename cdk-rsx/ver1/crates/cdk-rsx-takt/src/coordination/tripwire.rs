//! Concrete child/event envelopes for the fresh Tripwire experiment.
use super::*;
use cdk_rsx::tripwire::{Bytes, Text};
use cdk_rsx_reactor::tripwire_codec::{self as codec, Decode, Encode, MAX_MESSAGE};

#[cdk_rsx::tripwire::message]
struct TopicMessage {
    chain: u8,
    key: Bytes<1_000_000>,
}
impl Encode for Topic {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(TopicMessageArgs {
            chain: self.chain,
            key: &self.key,
        }
        .encode()?)
    }
}
impl Decode for Topic {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        TopicMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                chain: v.chain(),
                key: codec::bytes(v.key()?)?,
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct ChildRequestMessage {
    workflow: Text<256>,
    version: u32,
    input: Bytes<1_000_000>,
    chain: u8,
    topic: Bytes<1_000_000>,
    canister: [u8; 30],
    id: u64,
}
impl Encode for Request {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(ChildRequestMessageArgs {
            workflow: &self.workflow,
            version: self.version,
            input: &self.input,
            chain: self.topic.chain,
            topic: &self.topic.key,
            canister: codec::principal(self.target.canister),
            id: self.target.id,
        }
        .encode()?)
    }
}
impl Decode for Request {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        ChildRequestMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                workflow: codec::text(v.workflow()?)?,
                version: v.version(),
                input: codec::bytes(v.input()?)?,
                topic: Topic {
                    chain: v.chain(),
                    key: codec::bytes(v.topic()?)?,
                },
                target: WireAddress {
                    canister: codec::read_principal(v.canister())?,
                    id: v.id(),
                },
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct NoticeMessage {
    chain: u8,
    block: u64,
    topic: Bytes<1_000_000>,
    payload: Bytes<1_000_000>,
}
impl Encode for Notice {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(NoticeMessageArgs {
            chain: self.chain,
            block: self.block,
            topic: &self.topic,
            payload: &self.payload,
        }
        .encode()?)
    }
}
impl Decode for Notice {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        NoticeMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                chain: v.chain(),
                block: v.block(),
                topic: codec::bytes(v.topic()?)?,
                payload: codec::bytes(v.payload()?)?,
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct EventAddressMessage {
    namespace: u64,
    execution: u64,
    node: u32,
    visit: u64,
    version: u32,
}
impl Encode for EventAddress {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(EventAddressMessageArgs {
            namespace: self.namespace,
            execution: self.execution,
            node: self.node,
            visit: self.visit,
            version: self.version,
        }
        .encode()?)
    }
}
impl Decode for EventAddress {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        EventAddressMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                namespace: v.namespace(),
                execution: v.execution(),
                node: v.node(),
                visit: v.visit(),
                version: v.version(),
            })
        })?
    }
}
#[cdk_rsx::tripwire::message]
struct EventMessage {
    namespace: u64,
    execution: u64,
    node: u32,
    visit: u64,
    version: u32,
    chain: u8,
    block: u64,
    topic: Bytes<1_000_000>,
    payload: Bytes<1_000_000>,
}
impl Encode for Event {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        let t = &self.target;
        Ok(EventMessageArgs {
            namespace: t.namespace,
            execution: t.execution,
            node: t.node,
            visit: t.visit,
            version: t.version,
            chain: self.chain,
            block: self.block,
            topic: &self.topic,
            payload: &self.payload,
        }
        .encode()?)
    }
}
impl Decode for Event {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        EventMessage::with_slice(input, MAX_MESSAGE, |v| {
            Ok(Self {
                target: EventAddress {
                    namespace: v.namespace(),
                    execution: v.execution(),
                    node: v.node(),
                    visit: v.visit(),
                    version: v.version(),
                },
                chain: v.chain(),
                block: v.block(),
                topic: codec::bytes(v.topic()?)?,
                payload: codec::bytes(v.payload()?)?,
            })
        })?
    }
}
