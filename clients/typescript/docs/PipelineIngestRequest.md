
# PipelineIngestRequest


## Properties

Name | Type
------------ | -------------
`artifacts` | object
`async_mode` | boolean
`branch` | string
`cadence` | string
`campaign` | string
`commit` | string
`content` | string
`created_by_name` | string
`dry_run` | boolean
`environment` | object
`external_ref` | string
`format` | string
`iteration` | string
`iteration_reference` | string
`pipeline_url` | string
`provider` | string
`repo` | string
`run_name` | string
`source` | string

## Example

```typescript
import type { PipelineIngestRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "artifacts": null,
  "async_mode": null,
  "branch": null,
  "cadence": null,
  "campaign": null,
  "commit": null,
  "content": null,
  "created_by_name": null,
  "dry_run": null,
  "environment": null,
  "external_ref": null,
  "format": null,
  "iteration": null,
  "iteration_reference": null,
  "pipeline_url": null,
  "provider": null,
  "repo": null,
  "run_name": null,
  "source": null,
} satisfies PipelineIngestRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as PipelineIngestRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


