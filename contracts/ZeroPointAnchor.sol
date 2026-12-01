// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

contract ZeroPointAnchor {
    address public owner;
    uint256 public currentEpoch;

    struct FlareCheckpoint {
        uint256 epoch;
        uint8 axisId;
        bytes32 stateRoot;
        uint256 entropyScoreBps;
        uint256 timestamp;
    }

    mapping(uint256 => FlareCheckpoint) public checkpoints;

    event ZeroPointFlareCommitted(
        uint256 indexed epoch,
        uint8 indexed axisId,
        bytes32 stateRoot,
        uint256 entropyScoreBps
    );

    modifier onlyOwner() {
        require(msg.sender == owner, "UNAUTHORIZED");
        _;
    }

    constructor() {
        owner = msg.sender;
    }

    function commitFlare(
        uint8 axisId,
        bytes32 stateRoot,
        uint256 entropyScoreBps
    ) external onlyOwner returns (uint256 epoch) {
        epoch = ++currentEpoch;
        checkpoints[epoch] = FlareCheckpoint({
            epoch: epoch,
            axisId: axisId,
            stateRoot: stateRoot,
            entropyScoreBps: entropyScoreBps,
            timestamp: block.timestamp
        });

        emit ZeroPointFlareCommitted(epoch, axisId, stateRoot, entropyScoreBps);
    }
}
