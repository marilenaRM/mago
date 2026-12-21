<?php

declare(strict_types=1);

final class Query
{
    private ?DateTimeImmutable $begin = null;

    public function getBegin(): ?DateTimeImmutable
    {
        return $this->begin;
    }

    public function setBegin(?DateTimeImmutable $begin): void
    {
        $this->begin = $begin;
    }

    public function reset(): void
    {
        $this->begin = null;
    }
}

function year(Query $query): string
{
    if (null !== $query->getBegin()) {
        return $query->getBegin()->format('Y');
    }

    return '';
}

function afterSetter(Query $query): string
{
    if (null !== $query->getBegin()) {
        $query->setBegin(null);

        return $query->getBegin()->format('Y');
    }

    return '';
}

function afterVoidCall(Query $query): string
{
    if (null !== $query->getBegin()) {
        $query->reset();

        return $query->getBegin()->format('Y');
    }

    return '';
}
