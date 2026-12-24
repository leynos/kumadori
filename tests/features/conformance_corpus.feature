Feature: The shared conformance corpus accounts for every requirement
  Scenario: Every requirement has a consumer case or a cited waiver
    Given the committed corpus manifest
    When the corpus contract is validated
    Then validation succeeds
    And each consumer has a case or a waiver for each of R1 to R7

  Scenario: A case without a behaviour owner is rejected
    Given a manifest in which one case has an empty behaviour owner
    When the corpus contract is validated
    Then validation fails with a missing-owner fault naming that case

  Scenario: Draft-stack evidence cannot be recorded as implemented
    Given a case that cites an open pull request baseline
    And the case declares the implemented state
    When the corpus contract is validated
    Then validation fails with a state-mismatch fault naming that case

  Scenario: A requirement with no honest witness needs a waiver
    Given a manifest with no Diapason case for R6 and no waiver
    When the corpus contract is validated
    Then validation fails with an uncovered-requirement fault for diapason R6

  Scenario: A PowerShell-only witness does not cover the initial profile
    Given a manifest whose only Netsuke case for R3 has the powershell dialect
    When the corpus contract is validated
    Then validation fails with an uncovered-requirement fault for netsuke R3

  Scenario: A recorded gap that Kumadori addresses covers the requirement
    Given a manifest whose only initial-profile Netsuke case for R3 is a gap
    And the case states what Netsuke lacks for that dialect
    When the corpus contract is validated
    Then validation succeeds

  Scenario: A gap case must state the gap
    Given a manifest in which a gap case has an empty gap statement
    When the corpus contract is validated
    Then validation fails with a missing-gap fault naming that case

  Scenario: An authority-bearing observation is refused
    Given a manifest whose case observes the kind "allow"
    When the manifest is loaded
    Then loading fails and names the unknown observation kind
