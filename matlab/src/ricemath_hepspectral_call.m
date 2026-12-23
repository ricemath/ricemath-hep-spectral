function varargout = ricemath_hepspectral_call(name, varargin)
    % RICEMATH_HEPSPECTRAL_CALL Call one C export through the MEX gateway.
    %   out = ricemath_hepspectral_call(name, arg1, arg2, ...)
    %   [out, err] = ricemath_hepspectral_call(name, arg1, arg2, ...)
    %
    %   Checks that each argument is a real numeric array. A single argument
    %   selects the _f32 export. A function handle (a callback) is replaced by a
    %   guarded handle: an error in the user function is kept, the C library
    %   gets NaN, and the error is thrown again, unchanged, after the C call.
    %   The gateway applies the C library; this file does no arithmetic.
    %
    %   Error forms. With as many outputs as the function has values, a C status
    %   throws ricemath:hepspectral:<kind name>. With one output more, the last
    %   output is err and a C status does not throw: the value outputs are [] and
    %   err is a struct with status, kind_name, message, name and reason. On
    %   success err is []. An error that is not a C status always throws.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    [varargin, use_single, callback] = prepare(varargin);
    base = name;
    if use_single
        name = [name '_f32'];
    end
    error_form = nargout > value_count(base);
    count = max(nargout - error_form, 1);
    kind = 'phi';
    if strncmp(name, 'transverse_momentum', 19)
        kind = 'real';
    end
    if callback
        ricemath_hepspectral_guard('clear');
        varargin{1} = ricemath_hepspectral_guard('make', varargin{1}, kind);
    end
    [values, err] = run_mex(name, varargin, count, error_form, callback);
    varargout = values;
    if error_form
        varargout{nargout} = err;
    end
end

function [args, use_single, callback] = prepare(args)
    % Check the arguments; a numeric argument becomes a full double array.
    use_single = false;
    callback = false;
    for k = 1:numel(args)
        a = args{k};
        if isa(a, 'function_handle')
            callback = true;
            continue
        end
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
            error('ricemath:hepspectral:invalid', 'argument %d must be a real numeric array', k);
        end
        use_single = use_single || isa(a, 'single');
        args{k} = full(double(a));
    end
end

function [values, err] = run_mex(name, args, count, error_form, callback)
    % One gateway call. A callback error is kept and thrown again; a C status is
    % returned as err in the error form and thrown otherwise.
    values = cell(1, count);
    err = [];
    try
        [values{1:count}] = ricemath_hepspectral_mex(name, args{:});
    catch merr
        rethrow_kept(callback);
        err = status_struct(merr);
        if ~error_form || isempty(err)
            rethrow(merr);
        end
        values = repmat({[]}, 1, count);
    end
    rethrow_kept(callback);
end

function rethrow_kept(callback)
    % Throw again the error that a callback gave, unchanged.
    if callback
        kept = ricemath_hepspectral_guard('take');
        if ~isempty(kept)
            rethrow(kept);
        end
    end
end

function n = value_count(name)
    % Number of value outputs: the outputs on the first call line of the wrapper help.
    persistent counts
    if isempty(counts)
        counts = struct();
    end
    if isfield(counts, name)
        n = counts.(name);
        return
    end
    n = 1;
    here = fileparts(mfilename('fullpath'));
    file = fullfile(here, '..', 'generated', '+ricemath', '+hepspectral', [name '.m']);
    if exist(file, 'file') == 2
        pattern = '%\s+\[?([^=\]]*?)\]?\s*=\s*ricemath\.hepspectral\.';
        tok = regexp(fileread(file), pattern, 'tokens', 'once');
        if ~isempty(tok)
            n = max(numel(strfind(tok{1}, ',')) + 1, 1);
        end
    end
    counts.(name) = n;
end

function err = status_struct(merr)
    % The detail struct of a C status error from the gateway, or [] for any other error.
    err = [];
    prefix = 'ricemath:hepspectral:';
    names = {'invalid', 'length', 'overflow', 'null', 'internal'};
    if ~strncmp(merr.identifier, prefix, numel(prefix))
        return
    end
    kind_name = merr.identifier(numel(prefix) + 1:end);
    status = find(strcmp(kind_name, names));
    % Octave puts the name of the MEX file before the text; MATLAB does not.
    text = regexprep(merr.message, '^ricemath_hepspectral_mex: ', '');
    cut = strfind(text, ': ');
    if isempty(status) || isempty(cut)
        return
    end
    err = struct('status', status, 'kind_name', kind_name, 'message', text, ...
                 'name', text(1:cut(1) - 1), 'reason', text(cut(1) + 2:end));
end
