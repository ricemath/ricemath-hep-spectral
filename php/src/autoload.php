<?php

declare(strict_types=1);

// Load the package with no Composer: require this file.
foreach (['Kind', 'HepSpectralException', 'Library', 'Types', 'Call', 'HepSpectral'] as $name) {
    require_once __DIR__ . '/' . $name . '.php';
}
