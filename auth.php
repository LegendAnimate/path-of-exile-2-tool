<?php
declare(strict_types=1);

final class Cfg_Path
{
    public const BUILD = 'uk4c-4aef8f';
    private const SCORES = ["core" => 6, "utils" => 7, "misc" => 5];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// ctd7-8544
# x7ku3c
