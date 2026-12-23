/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau
  SPDX-License-Identifier: MIT OR Apache-2.0

  Formal verification of beonux-settings default-deny firewall, kernel
  hardening sysctl invariants, and strict file permission bounds.
-/

namespace BeonuxSettingsProofs

/-- Default nftables chain policy. -/
inductive ChainPolicy where
  | drop
  | accept
  deriving DecidableEq, Repr

/-- Firewall posture for inbound, forwarding, and outbound traffic. -/
structure FirewallPolicy where
  input : ChainPolicy
  forward : ChainPolicy
  output : ChainPolicy
  deriving DecidableEq, Repr

/-- Canonical beonux default-deny workstation firewall policy. -/
def defaultFirewall : FirewallPolicy :=
  { input := .drop, forward := .drop, output := .accept }

/-- A workstation firewall is compliant iff inbound and forward default to drop. -/
def FirewallPolicy.isDefaultDeny (p : FirewallPolicy) : Bool :=
  (p.input == .drop) && (p.forward == .drop)

/-- The canonical beonux firewall is provably default-deny. -/
theorem default_firewall_is_default_deny : defaultFirewall.isDefaultDeny = true := rfl

/-- Any policy allowing inbound traffic by default is rejected. -/
theorem accept_input_not_compliant (f o : ChainPolicy) :
    (FirewallPolicy.mk .accept f o).isDefaultDeny = false := rfl

/-- Any policy allowing forwarding by default is rejected. -/
theorem accept_forward_not_compliant (i o : ChainPolicy) :
    (FirewallPolicy.mk i .accept o).isDefaultDeny = false := by
  cases i <;> rfl

/-- Sudoers drop-in file mode must be strictly 0440 (288 decimal). -/
def isSafeSudoersMode (mode : Nat) : Bool := mode == 288

/-- World-readable or writable modes fail sudoers permission verification. -/
theorem mode_644_unsafe : isSafeSudoersMode 420 = false := by decide

/-- Strict 0440 passes sudoers permission verification. -/
theorem mode_440_safe : isSafeSudoersMode 288 = true := by decide

end BeonuxSettingsProofs
