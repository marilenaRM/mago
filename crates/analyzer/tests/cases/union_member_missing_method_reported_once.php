<?php

declare(strict_types=1);

final class Leaf
{
    public function end(): Leaf|Branch|Root
    {
        return $this;
    }
}

final class Branch
{
    public function leaf(): Leaf
    {
        return new Leaf();
    }
}

final class Root
{
}

function build(Leaf $leaf): void
{
    $leaf->end()->leaf();
}

function missingEverywhere(Leaf $leaf): void
{
    $leaf->end()->trunk();
}
