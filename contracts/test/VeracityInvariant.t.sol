// SPDX-License-Identifier: MIT
pragma solidity 0.8.28;

import {Veracity} from "../src/Veracity.sol";
import {Vm} from "./Veracity.t.sol";

contract EpisodeHandler {
    Vm private constant vm = Vm(address(uint160(uint256(keccak256("hevm cheat code")))));
    bytes32 public constant ID = keccak256("stateful episode");
    bytes32 private constant HASH = keccak256("artifact");
    bytes32 private constant SALT = keccak256("stateful test secret");
    address private constant CREATOR = address(0xC0);
    address private constant CHALLENGER = address(0xC1);
    address private constant TREASURY = address(0xF0);
    Veracity public veracity;
    mapping(uint256 => uint8) private committedVerdict;

    constructor() {
        vm.warp(1000);
        vm.deal(address(this), 100 ether);
        vm.deal(CREATOR, 100 ether);
        vm.deal(CHALLENGER, 100 ether);
        veracity = new Veracity(address(this));
        address[] memory jurors = new address[](5);
        for (uint256 i; i < 5; i++) {
            jurors[i] = address(uint160(0x100 + i));
            vm.deal(jurors[i], 100 ether);
        }
        veracity.registerEpisode(
            ID,
            Veracity.Config({
                creator: CREATOR,
                challenger: CHALLENGER,
                jurors: jurors,
                treasury: TREASURY,
                configurationHash: HASH,
                beta: 1000,
                gammaBps: 1000,
                winnerBps: 6000,
                jurorBps: 3000,
                protocolBps: 1000,
                postingDuration: 10,
                challengeDuration: 10,
                commitDuration: 10,
                revealDuration: 10
            })
        );
    }

    function post() external {
        vm.prank(CREATOR);
        try veracity.postClaim{value: 1000}(ID, HASH) {} catch {}
    }

    function challenge() external {
        vm.prank(CHALLENGER);
        try veracity.challenge{value: 1000}(ID, HASH) {} catch {}
    }

    function commit(uint8 jurorSeed, uint8 verdictSeed) external {
        uint256 index = uint256(jurorSeed) % 5;
        address juror = address(uint160(0x100 + index));
        uint8 verdict = verdictSeed % 2;
        bytes32 commitment = veracity.commitmentFor(ID, juror, verdict, HASH, SALT);
        vm.prank(juror);
        try veracity.commitVote{value: 100}(ID, commitment) {
            committedVerdict[index] = verdict;
        } catch {}
    }

    function reveal(uint8 jurorSeed) external {
        uint256 index = uint256(jurorSeed) % 5;
        vm.prank(address(uint160(0x100 + index)));
        try veracity.revealVote(ID, committedVerdict[index], HASH, SALT) {} catch {}
    }

    function advance(uint8 secondsSeed) external {
        vm.warp(block.timestamp + uint256(secondsSeed) % 11);
    }

    function settle() external {
        try veracity.settle(ID) {} catch {}
    }

    function expire() external {
        try veracity.expire(ID) {} catch {}
    }

    function withdraw(uint8 participantSeed) external {
        vm.prank(participant(participantSeed));
        try veracity.withdraw() {} catch {}
    }

    function transfer(uint8 senderSeed, uint8 recipientSeed, uint256 amountSeed) external {
        address sender = participant(senderSeed);
        uint256 available = veracity.credits(sender);
        vm.prank(sender);
        try veracity.transferCredits(participant(recipientSeed), available == 0 ? 0 : amountSeed % (available + 1)) {}
            catch {}
    }

    function participant(uint8 seed) private pure returns (address) {
        uint256 slot = uint256(seed) % 8;
        return slot == 0 ? CREATOR : slot == 1 ? CHALLENGER : slot == 2 ? TREASURY : address(uint160(0x100 + slot - 3));
    }

    function sumCredits() external view returns (uint256 sum) {
        sum = veracity.credits(CREATOR) + veracity.credits(CHALLENGER) + veracity.credits(TREASURY);
        for (uint256 i; i < 5; i++) {
            sum += veracity.credits(address(uint160(0x100 + i)));
        }
    }
}

contract VeracityInvariantTest {
    EpisodeHandler private handler;

    function setUp() public {
        handler = new EpisodeHandler();
    }

    function targetContracts() public view returns (address[] memory targets) {
        targets = new address[](1);
        targets[0] = address(handler);
    }

    // Forge also queries the optional StdInvariant filters during discovery.
    // All handler actions and senders are eligible. Keep these responses
    // explicit so a missing hook cannot look like a failed invariant.
    struct Selectors {
        address account;
        bytes4[] selectors;
    }

    struct ArtifactSelectors {
        string artifact;
        bytes4[] selectors;
    }

    struct TargetInterface {
        address account;
        string[] artifacts;
    }

    function targetArtifactSelectors() external pure returns (ArtifactSelectors[] memory) {
        return new ArtifactSelectors[](0);
    }

    function targetInterfaces() external pure returns (TargetInterface[] memory) {
        return new TargetInterface[](0);
    }

    function targetSelectors() external pure returns (Selectors[] memory) {
        return new Selectors[](0);
    }

    function excludeSelectors() external pure returns (Selectors[] memory) {
        return new Selectors[](0);
    }

    function targetSenders() external pure returns (address[] memory) {
        return new address[](0);
    }

    function excludeSenders() external pure returns (address[] memory) {
        return new address[](0);
    }

    function excludeContracts() external pure returns (address[] memory) {
        return new address[](0);
    }

    function targetArtifacts() external pure returns (string[] memory) {
        return new string[](0);
    }

    function excludeArtifacts() external pure returns (string[] memory) {
        return new string[](0);
    }

    function invariant_deposits_equal_locked_credits_and_withdrawn() public view {
        Veracity veracity = handler.veracity();
        require(
            veracity.totalDeposited() == veracity.totalLocked() + veracity.totalCredits() + veracity.totalWithdrawn(),
            "deposit conservation"
        );
        require(handler.sumCredits() == veracity.totalCredits(), "credit accounting");
    }

    function invariant_contract_balance_covers_all_outstanding_liabilities() public view {
        Veracity veracity = handler.veracity();
        require(address(veracity).balance >= veracity.totalLocked() + veracity.totalCredits(), "insolvent contract");
    }

    function invariant_episode_liability_or_historical_entitlements_equal_deposits() public view {
        Veracity veracity = handler.veracity();
        Veracity.EpisodeView memory episode = veracity.getEpisode(handler.ID());
        require(episode.totalDeposited == episode.lockedLiability + episode.totalCredited, "episode accounting");
    }
}
