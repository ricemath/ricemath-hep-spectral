function varargout = event_isotropy_work_len(particles)
%EVENT_ISOTROPY_WORK_LEN Call C export rm_hepspectral_event_isotropy_work_len for each element.
%   result = ricemath.hepspectral.event_isotropy_work_len(particles)
%   [result, err] = ricemath.hepspectral.event_isotropy_work_len(particles)
%
%   Inputs: real arrays; scalars broadcast; the input shape is kept.
%     particles: count
%   A single input calls the _f32 export and gives single.
%   Output: an array of the input shape.
%   Errors: ricemath:hepspectral:<kind> with the error detail text. With the
%   second output err, a C status does not throw: result is [] and err has the
%   fields status, kind_name, message, name and reason; err is [] on success.
%
%   Copyright (c) 2026 Kevin J. Rice
[varargout{1:max(nargout, 1)}] = ricemath_hepspectral_call('event_isotropy_work_len', particles);
end
