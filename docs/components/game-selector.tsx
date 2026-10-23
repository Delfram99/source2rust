'use client';

import Image from 'next/image';
import { Check, ChevronsUpDown } from 'lucide-react';
import { useState } from 'react';
import { Popover, PopoverContent, PopoverTrigger } from 'fumadocs-ui/components/ui/popover';
import { FullSearchTrigger, type FullSearchTriggerProps } from 'fumadocs-ui/layouts/shared/slots/search-trigger';
import { basePath } from '@/lib/shared';

const games = [
  { id: 'cs2', name: 'CS2', description: 'Counter-Strike 2', available: true },
  { id: 'deadlock', name: 'Deadlock', description: 'Not available yet', available: false },
  { id: 'dota2', name: 'Dota 2', description: 'Not available yet', available: false },
] as const;

function GameIcon({ id }: { id: typeof games[number]['id'] }) {
  return (
    <Image
      src={`${basePath}/games/${id}.jpg`}
      width={24}
      height={24}
      alt=""
      className="size-6 shrink-0 rounded-sm"
      unoptimized
    />
  );
}

export function GameSelector() {
  const [open, setOpen] = useState(false);

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        aria-label="Game: CS2"
        className="flex w-full items-center gap-2 rounded-lg border bg-fd-secondary/50 p-2 text-start text-sm font-medium text-fd-secondary-foreground transition-colors hover:bg-fd-accent data-[popup-open]:bg-fd-accent"
      >
        <GameIcon id="cs2" />
        CS2
        <ChevronsUpDown aria-hidden="true" className="ms-auto size-4 text-fd-muted-foreground" />
      </PopoverTrigger>
      <PopoverContent aria-label="Game documentation" className="flex flex-col gap-1 p-1">
        {games.map(game => (
          <button
            key={game.id}
            type="button"
            disabled={!game.available}
            onClick={() => setOpen(false)}
            className="flex w-full items-center gap-3 rounded-lg p-2 text-start enabled:hover:bg-fd-accent disabled:cursor-not-allowed disabled:opacity-50"
          >
            <GameIcon id={game.id} />
            <span className="flex-1">
              <span className="block text-sm font-medium">{game.name}</span>
              <span className="block text-xs text-fd-muted-foreground">{game.description}</span>
            </span>
            {game.available && <Check aria-label="Selected" className="size-4 text-fd-primary" />}
          </button>
        ))}
      </PopoverContent>
    </Popover>
  );
}

export function GameSearch(props: FullSearchTriggerProps) {
  return (
    <div className="flex flex-col gap-3">
      <GameSelector />
      <FullSearchTrigger {...props} />
    </div>
  );
}
