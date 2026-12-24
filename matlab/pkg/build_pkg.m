function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package tarball ricemath-hepspectral-<version>.tar.gz.
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   Copies matlab/src, matlab/generated/+ricemath, the MEX file, DESCRIPTION, an
    %   INDEX written from the function list of the MEX file, and both licence files
    %   into a staging folder under out_dir. It writes only below out_dir.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fullfile(here, '..', '..');
    if ~isfolder(out_dir)
        mkdir(out_dir);
    end
    desc = fileread(fullfile(here, 'DESCRIPTION'));
    tok = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once');
    name = 'ricemath-hepspectral';
    stage = fullfile(out_dir, 'stage');
    top = fullfile(stage, name);
    inst = fullfile(top, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), top);
    copyfile(fullfile(root, 'LICENSE-MIT'), top);
    copyfile(fullfile(root, 'LICENSE-APACHE'), top);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'COPYING'));
    write_index(fullfile(top, 'INDEX'), mex_file);
    tarball = fullfile(out_dir, [name '-' tok{1} '.tar.gz']);
    plain = fullfile(out_dir, [name '-' tok{1} '.tar']);
    tar(plain, name, stage);
    gzip(plain);
    delete(plain);
    movefile([plain '.gz'], tarball);
end

function write_index(path, mex_file)
    % Write the INDEX file: one line per bound function name.
    old = addpath(fileparts(mex_file));
    restore = onCleanup(@() path_restore(old));
    names = ricemath_hepspectral_mex('functions');
    fid = fopen(path, 'w');
    fprintf(fid, 'ricemath-hepspectral >> Ricemath HEP spectral functions\n');
    fprintf(fid, 'ricemath.hepspectral\n');
    for k = 1:numel(names)
        fprintf(fid, '  %s\n', names{k});
    end
    fclose(fid);
    clear restore;
end

function path_restore(old)
    % Put the search path back.
    path(old);
end
