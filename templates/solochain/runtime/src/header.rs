use sp_core::U256;
use sp_runtime::{
	codec::{Codec, Decode, DecodeWithMemTracking, Encode},
	generic::Digest,
	scale_info::TypeInfo,
	traits::{self, AtLeast32BitUnsigned, BlockNumber as BlockNumberT, Hash as HashT, MaybeDisplay, Member},
};

#[derive(
	Encode, Decode, DecodeWithMemTracking, PartialEq, Eq, Clone, sp_core::RuntimeDebug, TypeInfo,
)]
#[scale_info(skip_type_params(Hashing))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct AssetHeader<Number: Copy + Into<U256> + TryFrom<U256>, Hashing: HashT> {
	/// The parent hash.
	pub parent_hash: Hashing::Output,
	/// The block number.
	#[cfg_attr(
		feature = "serde",
		serde(
			serialize_with = "serialize_number",
			deserialize_with = "deserialize_number"
		)
	)]
	#[codec(compact)]
	pub number: Number,
	/// The state trie merkle root.
	pub state_root: Hashing::Output,
	/// The merkle root of the extrinsics.
	pub extrinsics_root: Hashing::Output,
	/// A chain-specific digest of data useful for light clients or referencing auxiliary data.
	pub digest: Digest,
	/// Custom asset trie merkle root.
	pub asset_root: Hashing::Output,
}

#[cfg(feature = "serde")]
pub fn serialize_number<S, T: Copy + Into<U256> + TryFrom<U256>>(
	val: &T,
	s: S,
) -> Result<S::Ok, S::Error>
where
	S: serde::Serializer,
{
	let u256: U256 = (*val).into();
	serde::Serialize::serialize(&u256, s)
}

#[cfg(feature = "serde")]
pub fn deserialize_number<'a, D, T: Copy + Into<U256> + TryFrom<U256>>(d: D) -> Result<T, D::Error>
where
	D: serde::Deserializer<'a>,
{
	let u256: U256 = serde::Deserialize::deserialize(d)?;
	TryFrom::try_from(u256).map_err(|_| serde::de::Error::custom("Try from failed"))
}

impl<Number, Hashing> traits::Header for AssetHeader<Number, Hashing>
where
	Number: BlockNumberT,
	Hashing: HashT,
{
	type Number = Number;
	type Hash = <Hashing as HashT>::Output;
	type Hashing = Hashing;

	fn new(
		number: Self::Number,
		extrinsics_root: Self::Hash,
		state_root: Self::Hash,
		parent_hash: Self::Hash,
		digest: Digest,
	) -> Self {
		// Default derivation of asset_root.
		let mut asset_root: Self::Hash = Hashing::hash_of(&(state_root, extrinsics_root));
		// If a pallet provided an ASRT digest item carrying an explicit asset_root (SCALE-encoded), use it.
		for item in &digest.logs {
			if let sp_runtime::generic::DigestItem::Other(data) = item {
				const TAG: &[u8; 4] = b"ASRT";
				if data.len() > TAG.len() && &data[..TAG.len()] == TAG {
					let mut bytes = &data[TAG.len()..];
					if let Ok(explicit) = <Self::Hash as Codec>::decode(&mut bytes) {
						asset_root = explicit;
						break;
					}
				}
			}
		}
		Self { number, extrinsics_root, state_root, parent_hash, digest, asset_root }
	}

	fn number(&self) -> &Self::Number { &self.number }
	fn set_number(&mut self, num: Self::Number) { self.number = num }

	fn extrinsics_root(&self) -> &Self::Hash { &self.extrinsics_root }
	fn set_extrinsics_root(&mut self, root: Self::Hash) { self.extrinsics_root = root }

	fn state_root(&self) -> &Self::Hash { &self.state_root }
	fn set_state_root(&mut self, root: Self::Hash) { self.state_root = root }

	fn parent_hash(&self) -> &Self::Hash { &self.parent_hash }
	fn set_parent_hash(&mut self, hash: Self::Hash) { self.parent_hash = hash }

	fn digest(&self) -> &Digest { &self.digest }
	fn digest_mut(&mut self) -> &mut Digest { &mut self.digest }
}

impl<Number, Hashing> AssetHeader<Number, Hashing>
where
	Number: Member
		+ core::hash::Hash
		+ Copy
		+ MaybeDisplay
		+ AtLeast32BitUnsigned
		+ Codec
		+ Into<U256>
		+ TryFrom<U256>,
	Hashing: HashT,
{
	/// Convenience helper for computing the hash of the header without having to import the trait.
	pub fn hash(&self) -> Hashing::Output { Hashing::hash_of(self) }
}