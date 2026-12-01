
# ContentArchive


## Properties

Name | Type
------------ | -------------
`custom_fields` | [Array&lt;ContentCustomFieldDef&gt;](ContentCustomFieldDef.md)
`manifest` | [ContentArchiveManifest](ContentArchiveManifest.md)
`option_lists` | [Array&lt;ContentOptionList&gt;](ContentOptionList.md)
`projects` | [Array&lt;ContentProjectBundle&gt;](ContentProjectBundle.md)

## Example

```typescript
import type { ContentArchive } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "custom_fields": null,
  "manifest": null,
  "option_lists": null,
  "projects": null,
} satisfies ContentArchive

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ContentArchive
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


