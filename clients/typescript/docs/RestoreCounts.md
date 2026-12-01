
# RestoreCounts


## Properties

Name | Type
------------ | -------------
`attachments_create` | number
`cases_create` | number
`cases_skip` | number
`cases_update` | number
`custom_fields_create` | number
`folders_create` | number
`requirements_create` | number
`requirements_skip` | number
`requirements_update` | number
`tags_create` | number
`tombstones_create` | number

## Example

```typescript
import type { RestoreCounts } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "attachments_create": null,
  "cases_create": null,
  "cases_skip": null,
  "cases_update": null,
  "custom_fields_create": null,
  "folders_create": null,
  "requirements_create": null,
  "requirements_skip": null,
  "requirements_update": null,
  "tags_create": null,
  "tombstones_create": null,
} satisfies RestoreCounts

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RestoreCounts
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


