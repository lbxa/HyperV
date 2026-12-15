"""Run the example dispute from registration through settlement on local Anvil."""

import asyncio
from pathlib import Path

from hyperv_api.generated import RegisterEpisode
from hyperv_api.local_engine import LocalEngine


async def main():
    registration = RegisterEpisode.model_validate_json(
        Path(__file__).with_suffix(".json").read_bytes()
    )
    episode = registration.episode_id
    async with LocalEngine() as local:
        client = local.client
        await client.wait_operation(
            await client.register_episode(registration, idempotency_key="register")
        )
        await client.wait_operation(
            await client.post_claim(
                episode, registration.creator_id, "29 is prime.", idempotency_key="claim"
            )
        )
        await client.wait_operation(
            await client.challenge(
                episode,
                registration.challenger_id,
                "I think 3 divides 29.",
                idempotency_key="challenge",
            )
        )
        for juror in registration.juror_ids:
            vote = await client.commit(
                episode,
                juror,
                "CREATOR_SUPPORTED",
                "None of 2, 3 or 5 divides 29.",
                idempotency_key=f"commit-{juror}",
            )
            await client.wait_operation(vote)

        # Advance this local chain to reveal, reveal committed votes, then settle.
        await local.finish_voting(episode)
        settlement = await client.get_settlement(episode)
        print(settlement.model_dump_json(indent=2))


if __name__ == "__main__":
    asyncio.run(main())
