import asyncio
from datetime import timedelta
from nostr_sdk import *


async def main():
    # Init logger
    init_logger(LogLevel.INFO)

    client = Client()

    # Add relays and connect
    relays = [
        "wss://relay.damus.io",
        "wss://nostr.wine",
    ]

    for value in relays:
        await client.add_relay(RelayUrl.parse(value))

    await client.connect()

    # Generate keys
    keys = Keys.generate()

    # Send an event using the Nostr Signer
    event = EventBuilder(kind=Kind.from_std(KindStandard.TEXT_NOTE), content="Hello!").finalize(keys)
    await client.send_event(event)

    # Mine a POW event and sign it with custom keys
    print("Mining a POW text note...")
    adapter = SingleThreadPow()
    unsigned_event = EventBuilder(kind=Kind.from_std(KindStandard.TEXT_NOTE), content="Hello with POW!").finalize_unsigned(keys.public_key())
    unsigned_event = await unsigned_event.mine_async(adapter, 20)
    event = unsigned_event.sign(keys)
    output = await client.send_event(event)
    print("Event sent:")
    print(f" hex:    {output.id.to_hex()}")
    print(f" bech32: {output.id.to_bech32()}")
    print(f" Successfully sent to:    {output.success}")
    print(f" Failed to send to: {output.failed}")

    await asyncio.sleep(2.0)

    # Get events from relays
    print("Getting events from relays...")
    f = Filter().author(keys.public_key())

    stream = await client.stream_events(target=ReqTarget.auto([f]), timeout=timedelta(seconds=10))

    while item := await stream.next():
        if item.event is not None:
            print(item.event.as_json())


if __name__ == '__main__':
    asyncio.run(main())
