// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/llm-streaming.md`, MIT).
//!
//! Disjoint `TokenUsage` accounting, closed `StreamChunk` protocol, and
//! `BlockAssembler` enforcing max-token tool-call dropping, interrupted-prefix
//! safety, and aligned `ReplayEnvelope` pruning.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Disjoint token accounting (`billed_input = input_tokens + cache_read_tokens + cache_write_tokens`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<u64>,
}

impl TokenUsage {
    #[must_use]
    pub fn billed_input(&self) -> u64 {
        self.input_tokens
            + self.cache_read_tokens.unwrap_or(0)
            + self.cache_write_tokens.unwrap_or(0)
    }
}

/// Terminal finish reason for a model stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FinishReason {
    Stop,
    ToolCalls,
    MaxTokens {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_tokens: Option<u32>,
    },
    Aborted {
        message: String,
    },
    Error {
        code: String,
        message: String,
    },
}

/// Kind of content block accumulated by [`BlockAssembler`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StreamBlockKind {
    Text,
    Reasoning,
    ToolCall,
}

/// One assembled content block emitted by [`BlockAssembler`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum AssembledBlock {
    Text {
        text: String,
    },
    Reasoning {
        text: String,
    },
    ToolCall {
        id: String,
        name: String,
        arguments: String,
    },
}

/// Raw streaming chunk protocol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum StreamChunk {
    BlockStart {
        index: usize,
        block_type: StreamBlockKind,
    },
    TextDelta {
        index: usize,
        text: String,
    },
    ReasoningDelta {
        index: usize,
        text: String,
    },
    ToolCallDelta {
        index: usize,
        id: String,
        #[serde(default)]
        name: Option<String>,
        arguments_delta: String,
    },
    BlockEnd {
        index: usize,
        block: AssembledBlock,
    },
    Usage {
        usage: TokenUsage,
    },
    Finish {
        reason: FinishReason,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replay_blocks: Option<Vec<Value>>,
    },
}

struct OpenBlock {
    kind: StreamBlockKind,
    text: String,
    tool_id: String,
    tool_name: String,
    closed: Option<AssembledBlock>,
}

/// Incremental assembler turning raw [`StreamChunk`] frames into safe blocks + aligned replay state.
#[derive(Default)]
pub struct BlockAssembler {
    blocks: BTreeMap<usize, OpenBlock>,
    usage: Option<TokenUsage>,
    finish: Option<FinishReason>,
    replay_blocks: Option<Vec<Value>>,
}

impl BlockAssembler {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Feeds one chunk; deltas arriving for an already-closed index are ignored.
    pub fn push(&mut self, chunk: StreamChunk) {
        match chunk {
            StreamChunk::BlockStart { index, block_type } => {
                self.blocks.entry(index).or_insert(OpenBlock {
                    kind: block_type,
                    text: String::new(),
                    tool_id: String::new(),
                    tool_name: String::new(),
                    closed: None,
                });
            }
            StreamChunk::TextDelta { index, text } => {
                let entry = self.blocks.entry(index).or_insert(OpenBlock {
                    kind: StreamBlockKind::Text,
                    text: String::new(),
                    tool_id: String::new(),
                    tool_name: String::new(),
                    closed: None,
                });
                if entry.closed.is_none() {
                    entry.text.push_str(&text);
                }
            }
            StreamChunk::ReasoningDelta { index, text } => {
                let entry = self.blocks.entry(index).or_insert(OpenBlock {
                    kind: StreamBlockKind::Reasoning,
                    text: String::new(),
                    tool_id: String::new(),
                    tool_name: String::new(),
                    closed: None,
                });
                if entry.closed.is_none() {
                    entry.text.push_str(&text);
                }
            }
            StreamChunk::ToolCallDelta {
                index,
                id,
                name,
                arguments_delta,
            } => {
                let entry = self.blocks.entry(index).or_insert(OpenBlock {
                    kind: StreamBlockKind::ToolCall,
                    text: String::new(),
                    tool_id: id.clone(),
                    tool_name: String::new(),
                    closed: None,
                });
                if entry.closed.is_none() {
                    if entry.tool_id.is_empty() {
                        entry.tool_id = id;
                    }
                    if let Some(n) = name {
                        entry.tool_name.push_str(&n);
                    }
                    entry.text.push_str(&arguments_delta);
                }
            }
            StreamChunk::BlockEnd { index, block } => {
                let entry = self.blocks.entry(index).or_insert(OpenBlock {
                    kind: match &block {
                        AssembledBlock::Text { .. } => StreamBlockKind::Text,
                        AssembledBlock::Reasoning { .. } => StreamBlockKind::Reasoning,
                        AssembledBlock::ToolCall { .. } => StreamBlockKind::ToolCall,
                    },
                    text: String::new(),
                    tool_id: String::new(),
                    tool_name: String::new(),
                    closed: None,
                });
                if entry.closed.is_none() {
                    entry.closed = Some(block);
                }
            }
            StreamChunk::Usage { usage } => {
                self.usage = Some(usage);
            }
            StreamChunk::Finish {
                reason,
                replay_blocks,
            } => {
                self.finish = Some(reason);
                self.replay_blocks = replay_blocks;
            }
        }
    }

    fn build_with_replay(&self) -> (Vec<AssembledBlock>, Option<Vec<Value>>) {
        let drop_tools = matches!(self.finish, Some(FinishReason::MaxTokens { .. }));
        let raw_replay = self.replay_blocks.as_deref();
        let aligned_replay = raw_replay.filter(|r| r.len() == self.blocks.len());

        let mut out = Vec::new();
        let mut kept_replay = aligned_replay.map(|_| Vec::new());

        for (pos, entry) in self.blocks.values().enumerate() {
            let block = entry.closed.clone().unwrap_or_else(|| match entry.kind {
                StreamBlockKind::Text => AssembledBlock::Text {
                    text: entry.text.clone(),
                },
                StreamBlockKind::Reasoning => AssembledBlock::Reasoning {
                    text: entry.text.clone(),
                },
                StreamBlockKind::ToolCall => AssembledBlock::ToolCall {
                    id: entry.tool_id.clone(),
                    name: entry.tool_name.clone(),
                    arguments: entry.text.clone(),
                },
            });
            if drop_tools && matches!(block, AssembledBlock::ToolCall { .. }) {
                continue;
            }
            if let (Some(dst), Some(src)) = (&mut kept_replay, aligned_replay) {
                dst.push(src[pos].clone());
            }
            out.push(block);
        }
        (out, kept_replay)
    }

    /// Returns assembled blocks; drops tool calls when finish reason is `max-tokens`.
    #[must_use]
    pub fn blocks(&self) -> Vec<AssembledBlock> {
        self.build_with_replay().0
    }

    /// Returns replay block metadata strictly aligned with [`Self::blocks`].
    #[must_use]
    pub fn replay_blocks(&self) -> Option<Vec<Value>> {
        self.build_with_replay().1
    }

    /// Returns only non-whitespace text and reasoning blocks safe for interrupted finalization.
    #[must_use]
    pub fn interrupted_blocks(&self) -> Vec<AssembledBlock> {
        self.blocks()
            .into_iter()
            .filter(|b| match b {
                AssembledBlock::Text { text } | AssembledBlock::Reasoning { text } => {
                    !text.trim().is_empty()
                }
                AssembledBlock::ToolCall { .. } => false,
            })
            .collect()
    }

    #[must_use]
    pub fn usage(&self) -> Option<TokenUsage> {
        self.usage
    }

    #[must_use]
    pub fn finish(&self) -> FinishReason {
        self.finish.clone().unwrap_or(FinishReason::Stop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn max_tokens_drops_tool_calls_and_prunes_replay_envelope_in_lockstep() {
        let mut asm = BlockAssembler::new();
        asm.push(StreamChunk::TextDelta {
            index: 0,
            text: "Working on it".into(),
        });
        asm.push(StreamChunk::BlockEnd {
            index: 0,
            block: AssembledBlock::Text {
                text: "Working on it".into(),
            },
        });
        // Late delta after block-end must be ignored.
        asm.push(StreamChunk::TextDelta {
            index: 0,
            text: "CORRUPT".into(),
        });
        asm.push(StreamChunk::ToolCallDelta {
            index: 1,
            id: "call_1".into(),
            name: Some("shell".into()),
            arguments_delta: "{\"cmd\":\"ls".into(),
        });
        asm.push(StreamChunk::Usage {
            usage: TokenUsage {
                input_tokens: 100,
                cache_read_tokens: Some(50),
                cache_write_tokens: Some(25),
                output_tokens: 40,
                total_tokens: Some(215),
                reasoning_tokens: Some(10),
            },
        });
        asm.push(StreamChunk::Finish {
            reason: FinishReason::MaxTokens {
                max_tokens: Some(40),
            },
            replay_blocks: Some(vec![json!({"b": 0}), json!({"b": 1})]),
        });

        let blocks = asm.blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(
            blocks[0],
            AssembledBlock::Text {
                text: "Working on it".into()
            }
        );
        assert_eq!(asm.replay_blocks(), Some(vec![json!({"b": 0})]));
        assert_eq!(asm.usage().unwrap().billed_input(), 175);
        assert_eq!(asm.interrupted_blocks().len(), 1);
    }
}
